// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-truncation.cc, src/maglev/maglev-truncation.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseOpProperties, eq, optional, optional_2};
use crate::lib::ostream::{basic_ostream, shl, shl_2, shl_3, shl_4};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::string::CharTraitsI8;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::{MAX_SAFE_INTEGER_UINT64, MAX_UINT32, MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK};
use crate::src::common::operation::Operation;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::turboshaft::turbolev_graph_builder::Process_3;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::Call;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::GetDeoptFrameForEagerDeopt;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeBrief};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, Process_2, ProcessingState};
use crate::src::maglev::maglev_ir::{
    ChangeInt32ToFloat64, CheckCacheIndicesNotCleared, ControlNode, Dead, DeoptFrame, DeoptInfo, EagerDeoptInfo,
    FixedInputNodeTMixinFloat64SpeculateSafeAdd, Float64Add, Float64BinaryNode, Float64Constant, Float64Divide,
    Float64Multiply, Float64SpeculateSafeAdd, Float64Subtract, INPUT_COUNT_2, Identity, Input, Int32Add,
    Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseOr, Int32BitwiseXor, Int32Divide, Int32Multiply,
    Int32MultiplyWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, LazyDeoptInfo, MaybeGrowFastElements, Node, NodeBase, NodeBaseInputsClosure, NodeTMixin,
    NodeTMixinMaybeGrowFastElements, NodeTMixinUpdateJSArrayLength, OpProperties, Opcode, Phi,
    ReduceInterruptBudgetForLoop, ReturnedValue, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32, TruncateHoleyFloat64ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32, UpdateJSArrayLength,
    ValueNode, ValueRepresentation, int32_identity_with_opcode, is_commutative_node,
    is_int32_bitwise_binary_operation_node, opcode_to_string,
};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducerTruncationProcessor};
use crate::src::numbers::conversions::double_to_int32;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneAbslFlatHashMapIsize;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapValueNodeIsize;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetValueNodePtrPairZoneAllocatorIsize;

/// Truncating an operation to Int32 replaces a rounded Number result by an
/// exact wrapping one, so it is only value equivalent while every intermediate
/// it is computed from stays exactly representable as a double. One past
/// Number.MAX_SAFE_INTEGER: 2^53 is still exactly representable.
pub const MAX_EXACTLY_REPRESENTABLE_VALUE: isize = MAX_SAFE_INTEGER_UINT64 as isize + 1;

pub const MAX_SATURATED_VALUE: isize = MAX_EXACTLY_REPRESENTABLE_VALUE + 1;

#[inline]
pub unsafe fn refined_input_range(mut node: *mut ValueNode) -> Range {
    node = ValueNode::unwrap_identities(node);
    let mut refined = Range::all();
    match NodeBase::opcode(&raw const (*node).base.base) {
        Opcode::Int32BitwiseAnd => {
            for i in 0..2i32 {
                let mut mask = NodeBase::try_get_int32_constant_input(&raw mut (*node).base.base, i);
                if mask.to_bool() && *optional::<i32>::deref_mut(&raw mut mask) >= 0 {
                    refined = Range::with_max(0, *optional::<i32>::deref_mut(&raw mut mask) as isize);
                    break;
                }
            }
        }
        Opcode::Int32ShiftRight => {
            let mut shift = NodeBase::try_get_int32_constant_input(&raw mut (*node).base.base, 1);
            if shift.to_bool() {
                let s = *optional::<i32>::deref_mut(&raw mut shift) & 0x1f;
                refined = Range::with_max((-2147483647i32 - 1) as isize >> s, 2147483647 >> s);
            }
        }
        Opcode::Int32ShiftRightLogical => {
            let mut shift = NodeBase::try_get_int32_constant_input(&raw mut (*node).base.base, 1);
            if shift.to_bool() {
                let s = *optional::<i32>::deref_mut(&raw mut shift) & 0x1f;
                refined = Range::with_max(0, 4294967295 >> s);
            }
        }
        _ => {}
    }
    Range::intersect(refined, ValueNode::get_static_range(node))
}

#[inline]
pub unsafe fn get_max_exact_value_of_range(range: Range) -> isize {
    if range.is_empty() {
        return MAX_SATURATED_VALUE;
    }
    let mut min = Range::min(&raw const range);
    let mut max = Range::max(&raw const range);
    if !min.base.base.base.base.base.has_value() || !max.base.base.base.base.base.has_value() {
        return MAX_SATURATED_VALUE;
    }
    if *optional::<isize>::deref_mut(&raw mut min) < -MAX_EXACTLY_REPRESENTABLE_VALUE
        || *optional::<isize>::deref_mut(&raw mut max) > MAX_EXACTLY_REPRESENTABLE_VALUE
    {
        return MAX_SATURATED_VALUE;
    }
    (*optional::<isize>::deref_mut(&raw mut min)).wrapping_neg().max(*optional::<isize>::deref_mut(&raw mut max))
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
    pub unsafe fn destroy(this: *mut Self) { ZoneAbslFlatHashMapIsize::destroy(&raw mut (*this).max_exact_value); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        ZoneAbslFlatHashMapIsize::construct(&raw mut (*this).max_exact_value, Graph::zone(graph), 0);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs_2::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, T: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<T, NodeT>::opcode::<N>(
            node as *const NodeTMixin<T, NodeT>,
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

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        LazyDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure<NodeT>>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs_2::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs_3::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        LazyDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure<NodeT>>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            if Self::get_max_exact_value(this, node as *mut ValueNode) > MAX_EXACTLY_REPRESENTABLE_VALUE {
                ValueNode::set_can_truncate_to_int32(node as *mut ValueNode, false);
                Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
                return ProcessResult::Continue;
            }
            // Otherwise don't unset truncation...
            return ProcessResult::Continue;
        }
        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_9<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_10<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            if Self::get_max_exact_value(this, node as *mut ValueNode) > MAX_EXACTLY_REPRESENTABLE_VALUE {
                ValueNode::set_can_truncate_to_int32(node as *mut ValueNode, false);
                Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
                return ProcessResult::Continue;
            }
            // Otherwise don't unset truncation...
            return ProcessResult::Continue;
        }
        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_11<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        LazyDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure<NodeT>>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs_2::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_12<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_13<NodeT: Copy, const N: u16>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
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

        Self::unset_can_truncate_to_int32_inputs_4::<NodeT>(this, node);
        ProcessResult::Continue
    }

    /// Non-value nodes.
    #[inline]
    pub unsafe fn process_14<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_15<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_16<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::unset_can_truncate_to_int32_inputs_2::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_17<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_3<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_3::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_18<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_3<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_3::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        Self::unset_can_truncate_to_int32_inputs_2::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_19<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_3<NodeT>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_3::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        Self::unset_can_truncate_to_int32_inputs::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_20<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_4<NodeT>>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_4::<NodeT> { this_: this, _of: std::marker::PhantomData },
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_21<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::unset_can_truncate_to_int32_inputs_5::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_22<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::unset_can_truncate_to_int32_inputs_4::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_23<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::unset_can_truncate_to_int32_inputs_3::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes<NodeT: Copy, const I: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, I).node(), false);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_2<NodeT: Copy, const I: i32, const N: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, I).node(), false);
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes::<NodeT, N>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_3<NodeT: Copy, const N: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes::<NodeT, N>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_4<NodeT: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_2::<NodeT, N, M>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_0<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_1::<NodeT>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_1<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, 1).node(), false);
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_2::<NodeT, 2, 3>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_2<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes::<NodeT, 0>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_2::<NodeT, 0, 1>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_3<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_3::<NodeT, 1>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_4<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_4::<NodeT, 1, 2>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_5<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_0::<NodeT>(this, node);
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_2<MaybeGrowFastElements>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_2::<MaybeGrowFastElements> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if is_int32_bitwise_binary_operation_node(NodeTMixinMaybeGrowFastElements::opcode::<
            { NodeBase::OPCODE_OF_MAYBE_GROW_FAST_ELEMENTS as u16 },
        >(node as *const NodeTMixinMaybeGrowFastElements))
        {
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

        Self::unset_can_truncate_to_int32_inputs_maybe_grow_fast_elements(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixinUpdateJSArrayLength::opcode::<
            { NodeBase::OPCODE_OF_UPDATE_JS_ARRAY_LENGTH as u16 },
        >(node as *const NodeTMixinUpdateJSArrayLength))
        {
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

        Self::unset_can_truncate_to_int32_inputs_update_js_array_length(this, node);
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessorProcessClosure_2<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessorProcessClosure_2<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::unset_can_truncate_to_int32_for_deopt_frame_input((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessorProcessClosure<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessorProcessClosure<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::unset_can_truncate_to_int32_for_deopt_frame_input((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn process_change_int32_to_float64(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base) {
            Self::unset_can_truncate_to_int32_inputs_2::<ChangeInt32ToFloat64>(this, node);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_3<CheckCacheIndicesNotCleared>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_3::<CheckCacheIndicesNotCleared> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        Self::unset_can_truncate_to_int32_inputs_3::<CheckCacheIndicesNotCleared>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_3<ReduceInterruptBudgetForLoop>>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_3::<ReduceInterruptBudgetForLoop> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        LazyDeoptInfo::for_each_input::<PropagateTruncationProcessorProcessClosure_4<ReduceInterruptBudgetForLoop>>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessorProcessClosure_4::<ReduceInterruptBudgetForLoop> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessorProcessClosure_3<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessorProcessClosure_3<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::unset_can_truncate_to_int32_for_deopt_frame_input((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessorProcessClosure_4<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessorProcessClosure_4<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::unset_can_truncate_to_int32_for_deopt_frame_input((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn process_identity(this: *mut Self, node: *mut Identity) -> ProcessResult {
        Self::process_single_input_special_node(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn process_returned_value(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        Self::process_single_input_special_node(this, &raw mut (*node).base.base)
    }

    #[inline]
    pub unsafe fn process_dead(this: *mut Self, node: *mut Dead) -> ProcessResult { ProcessResult::Continue }

    // TODO(victorgomes): We can only truncate CheckedHoleyFloat64ToInt32
    // inputs if we statically know they are in Int32 range.

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unwrap_for_truncation(mut node: *mut ValueNode) -> *mut ValueNode {
        node = ValueNode::unwrap_identities(node);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&raw const (*node).base.base) {
            return ValueNode::unwrap_identities(NodeBase::input_node(&raw mut (*node).base.base, 0));
        }
        node
    }

    #[inline]
    pub unsafe fn is_truncatable_additive_operation(node: *mut ValueNode) -> bool {
        ValueNode::can_truncate_to_int32(node) && is_additive_operation(NodeBase::opcode(&raw const (*node).base.base))
    }

    /// Largest absolute value an input can hold, as an operand of `user_opcode`.
    #[inline]
    pub unsafe fn get_max_exact_input_value(user_opcode: Opcode, mut node: *mut ValueNode) -> isize {
        node = Self::unwrap_for_truncation(node);
        let constant = NodeBase::try_cast::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>(
            &raw mut (*node).base.base,
        );
        if !constant.is_null() {
            return get_max_exact_value_of_range(ValueNode::get_static_range(constant as *const ValueNode));
        }
        // A multiply this pass truncates keeps only the low 32 bits of a product
        // that its own safe integer check bounds by 2^53, so charge the product.
        if (matches!(NodeBase::opcode(&raw const (*node).base.base), Opcode::Int32MultiplyWithOverflow)
            || matches!(NodeBase::opcode(&raw const (*node).base.base), Opcode::Float64Multiply))
            && ValueNode::can_truncate_to_int32(node)
        {
            return get_max_exact_value_of_range(Range::mul(
                refined_input_range(NodeBase::input_node(&raw mut (*node).base.base, 0)),
                refined_input_range(NodeBase::input_node(&raw mut (*node).base.base, 1)),
            ));
        }
        if ValueNode::is_int32(node) || ValueNode::is_uint32(node) {
            return MAX_UINT32 as isize;
        }
        // An operand the pass leaves untruncated has nothing truncated below it
        // either, since refusing a node also refuses everything it is computed
        // from, so its static range still describes the value it holds.
        let mut max_abs_value = get_max_exact_value_of_range(ValueNode::get_static_range(node));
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
    pub unsafe fn get_max_exact_value(this: *mut Self, root: *mut ValueNode) -> isize {
        // Anything above the largest exactly representable value is
        // indistinguishable for our purposes, so saturate there rather than risk
        // overflowing the sum.
        let add_saturated = GetMaxExactValueClosure { _empty: 0 };
        // The additions walked here are acyclic: a value cycle passes through a
        // Phi, and a Phi is not an additive operation, so it ends the walk as an
        // operand.
        rt::object!(
            SmallVector<*mut ValueNode, 16>,
            stack = <SmallVector<*mut ValueNode, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(
                initializer_list::<*mut ValueNode> {
                    __begin: &[root] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size: 1
                },
                rt::zeroed!(allocator<*mut ValueNode>)
            )
        );
        while !<SmallVector<*mut ValueNode, 16>>::empty(stack) {
            let mut node = *<SmallVector<*mut ValueNode, 16>>::back(stack);
            if RawHashSetValueNodePtrPairZoneAllocatorIsize::contains::<
                *mut ValueNode,
                map_slot_type<*mut ValueNode, isize>,
                FlatHashMapPolicyBase,
            >(&raw const (*this).max_exact_value.base.base.base, &raw const node)
            {
                <SmallVector<*mut ValueNode, 16>>::pop_back(stack, 1);
                continue;
            }
            // Resolve first: queue up every operand still missing a bound, and come
            // back to this node once they all have one.
            let mut has_pending_input = false;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::unwrap_for_truncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                if Self::is_truncatable_additive_operation(input)
                    && !RawHashSetValueNodePtrPairZoneAllocatorIsize::contains::<
                        *mut ValueNode,
                        map_slot_type<*mut ValueNode, isize>,
                        FlatHashMapPolicyBase,
                    >(&raw const (*this).max_exact_value.base.base.base, &raw const input)
                {
                    <SmallVector<*mut ValueNode, 16>>::push_back(stack, input);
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
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::unwrap_for_truncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                max_abs_value = GetMaxExactValueClosure::call(
                    &raw const add_saturated,
                    max_abs_value,
                    if Self::is_truncatable_additive_operation(input) {
                        *RawHashMapValueNodeIsize::at::<*mut ValueNode>(
                            &raw mut (*this).max_exact_value.base.base,
                            &raw const input,
                        )
                    } else {
                        Self::get_max_exact_input_value(NodeBase::opcode(&raw const (*node).base.base), input)
                    },
                );
                i += 1;
            }
            <SmallVector<*mut ValueNode, 16>>::pop_back(stack, 1);
            RawHashSetValueNodePtrPairZoneAllocatorIsize::emplace::<*mut isize>(
                &raw mut (*this).max_exact_value.base.base.base,
                &raw mut node,
                &raw mut max_abs_value,
            );
        }
        *RawHashMapValueNodeIsize::at::<*mut ValueNode>(&raw mut (*this).max_exact_value.base.base, &raw const root)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetMaxExactValueClosure {
    pub _empty: u8,
}

impl GetMaxExactValueClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: isize, b: isize) -> isize {
        if a > MAX_EXACTLY_REPRESENTABLE_VALUE.wrapping_sub(b) {
            return MAX_SATURATED_VALUE;
        }
        a.wrapping_add(b)
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_4::<MaybeGrowFastElements, 2, 3>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_update_js_array_length(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, 0).node(), false);
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_3::<UpdateJSArrayLength, 2>(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_maybe_grow_fast_elements(this, node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_update_js_array_length(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        Self::unset_can_truncate_to_int32_for_fixed_input_nodes_update_js_array_length(this, node);
    }

    #[inline]
    pub unsafe fn process_single_input_special_node(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(node) {
            let input_node = NodeBase::input_node(&raw mut (*node).base.base, 0);
            if !matches!(ValueNode::value_representation(input_node), ValueRepresentation::Tagged) {
                ValueNode::set_can_truncate_to_int32(input_node, false);
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_deopt_frame_input(this: *mut Self, node: *mut ValueNode) {
        // TODO(victorgomes): Technically if node is in the int32 range, this use
        // would still allow truncation.
        if !ValueNode::is_tagged(node) {
            ValueNode::set_can_truncate_to_int32(node, false);
        }
    }
}

impl<NodeT: Copy, T: Copy, const N: u16> Process_2<NodeT, T, N> for PropagateTruncationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        PropagateTruncationProcessor::process_3::<NodeT, T, N>(this, node)
    }
}

impl<NodeT: Copy> Call for PropagateTruncationProcessorProcessClosure_2<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessorProcessClosure_2::<NodeT>::call(this, node)
    }
}

impl<NodeT: Copy> Call for PropagateTruncationProcessorProcessClosure<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessorProcessClosure::<NodeT>::call(this, node)
    }
}

impl<NodeT: Copy> Call for PropagateTruncationProcessorProcessClosure_3<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessorProcessClosure_3::<NodeT>::call(this, node)
    }
}

impl<NodeT: Copy> Call for PropagateTruncationProcessorProcessClosure_4<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessorProcessClosure_4::<NodeT>::call(this, node)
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
    pub current_node: *mut NodeBase,
}

impl TruncationProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevReducerTruncationProcessor::destroy(&raw mut (*this).reducer); }
}

impl Destroy<(), (), (), 0, 0, 0> for TruncationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TruncationProcessor::destroy(this) }
}

impl TruncationProcessor {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        MaglevReducerTruncationProcessor::construct(
            &raw mut (*this).reducer,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).current_node_index = 0;
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: PreProcessNode<T> + PostProcessNode<T>,
    {
        <Self as PreProcessNode<T>>::pre_process_node(this, node as *mut T, state);
        <Self as PostProcessNode<T>>::post_process_node(this, node as *mut T);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_binary_op<InputNodeT: Copy, const N: u16, NodeT: Copy, const M: u8>(
        this: *mut Self,
        node: *mut InputNodeT,
    ) {
        if !ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            return;
        }
        let on = Self::non_int32_input_count(this, node as *mut ValueNode);
        match on {
            0 => {
                // All inputs are Int32, truncate node.
                Self::ensure_truncated_int32_inputs(this, node as *mut ValueNode);
                if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl_2::<StdoutStream, *const i8, CharTraitsI8>(
                                shl::<StdoutStream, 5>(
                                    shl_4::<StdoutStream, *const PrintNodeBrief>(
                                        shl::<StdoutStream, 12>(
                                            shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                            rt::literal(b"truncating \0"),
                                        ),
                                        &PrintNodeBrief::new(node as *const NodeBase),
                                    ),
                                    rt::literal(b" to \0"),
                                ),
                                opcode_to_string(Opcode::opcode(N)),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::overwrite_with_2::<NodeT, N>(node as *mut NodeBase);
            }
            1 | 2 => {
                if on == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::convert_inputs_to_float64(this, node as *mut ValueNode);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode::<InputNodeT, M>::set_range(
                    node as *mut Float64BinaryNode<InputNodeT, M>,
                    Range::all(),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn process_int32_arithmetic_operation_with_overflow<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        if !ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            return;
        }
        if matches!(
            NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
                node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>
            ),
            Opcode::Int32AddWithOverflow
        ) {
            if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 13>(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 12>(
                                    shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                    rt::literal(b"truncating \0"),
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            rt::literal(b" to Int32Add\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            NodeBase::overwrite_with_with_new_opcode(
                node as *mut NodeBase,
                Opcode::Int32Add,
                optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_nullopt_t(NULLOPT),
            );
        } else {
            if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 18>(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 12>(
                                    shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                    rt::literal(b"truncating \0"),
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            rt::literal(b" to Int32Subtract\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            NodeBase::overwrite_with_with_new_opcode(
                node as *mut NodeBase,
                Opcode::Int32Subtract,
                optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_nullopt_t(NULLOPT),
            );
        }
        // TODO(marja): To support Int32DivideWithOverflow, we need to be able to
        // reason about ranges.
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_binary_operation<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if is_commutative_node(Opcode::opcode(N)) {
            let left = NodeBase::try_get_int32_constant_input(node as *mut NodeBase, 0);
            if left.to_bool() && eq(&raw const left, &int32_identity_with_opcode(Opcode::opcode(N))) {
                if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 17>(
                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                    shl::<StdoutStream, 18>(
                                        shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                        rt::literal(b"eliding identity \0"),
                                    ),
                                    &PrintNodeBrief::new(node as *const NodeBase),
                                ),
                                rt::literal(b" with left input\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::overwrite_with_identity_to(
                    node as *mut NodeBase,
                    NodeBase::input_node(node as *mut NodeBase, 1),
                );
                return ProcessResult::Remove;
            }
        }
        let right = NodeBase::try_get_int32_constant_input(node as *mut NodeBase, 1);
        if right.to_bool() && eq(&raw const right, &int32_identity_with_opcode(Opcode::opcode(N))) {
            if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 18>(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 18>(
                                    shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                    rt::literal(b"eliding identity \0"),
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            rt::literal(b" with right input\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            NodeBase::overwrite_with_identity_to(node as *mut NodeBase, NodeBase::input_node(node as *mut NodeBase, 0));
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        Self::pre_process_node_phi(this, node, state);
        Self::post_process_node_phi(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_float64_binary_op::<
            Float64Add,
            { NodeBase::OPCODE_OF_INT32_ADD as u16 },
            Int32Add,
            { Operation::Add as u8 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_float64_binary_op::<
            Float64Subtract,
            { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 },
            Int32Subtract,
            { Operation::Subtract as u8 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_float64_binary_op::<
            Float64Multiply,
            { NodeBase::OPCODE_OF_INT32_MULTIPLY as u16 },
            Int32Multiply,
            { Operation::Multiply as u8 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_float64_binary_op::<
            Float64Divide,
            { NodeBase::OPCODE_OF_INT32_DIVIDE as u16 },
            Int32Divide,
            { Operation::Divide as u8 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::process_truncated_conversion(this, &raw mut (*node).base.base.base.base);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::process_truncated_conversion(this, &raw mut (*node).base.base.base.base);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::process_truncated_conversion(this, &raw mut (*node).base.base.base.base);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::process_truncated_conversion(this, &raw mut (*node).base.base.base.base);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_int32_arithmetic_operation_with_overflow::<
            Int32AddWithOverflow,
            { NodeBase::OPCODE_OF_INT32_ADD_WITH_OVERFLOW as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_int32_arithmetic_operation_with_overflow::<
            Int32SubtractWithOverflow,
            { NodeBase::OPCODE_OF_INT32_SUBTRACT_WITH_OVERFLOW as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow_(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_int32_multiply_with_overflow(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32BitwiseAnd,
            { NodeBase::OPCODE_OF_INT32_BITWISE_AND as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32BitwiseOr,
            { NodeBase::OPCODE_OF_INT32_BITWISE_OR as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32ShiftLeft,
            { NodeBase::OPCODE_OF_INT32_SHIFT_LEFT as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32BitwiseXor,
            { NodeBase::OPCODE_OF_INT32_BITWISE_XOR as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32ShiftRight,
            { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::process_int32_bitwise_binary_operation::<
            Int32ShiftRightLogical,
            { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT_LOGICAL as u16 },
        >(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add_(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::process_float64_speculate_safe_add(this, node);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase {
        check_not_null!((*this).current_node, c"(current_node_) != nullptr");
        (*this).current_node
    }

    #[inline]
    pub unsafe fn is_safe_int_input_or_phi(this: *mut Self, node: *mut ValueNode, index: i32) -> bool {
        let input = NodeBase::input_node(&raw mut (*node).base.base, index);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*input).base.base) {
            return true;
        }
        if NodeBase::is_conversion(&raw const (*input).base.base) {
            return Self::is_safe_int_input_or_phi(this, input, 0);
        }
        ValueNode::get_static_range(input).is_safe_int()
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(this: *mut Self, node: *mut Float64SpeculateSafeAdd) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            // Don't truncate this node.
            NodeBase::overwrite_with_float64_add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        if Float64BinaryNode::<Float64SpeculateSafeAdd, { Operation::Add as u8 }>::range(
            node as *const Float64BinaryNode<Float64SpeculateSafeAdd, { Operation::Add as u8 }>,
        )
        .is_safe_int()
        {
            // Non-speculating truncation.
            Self::process_float64_binary_op::<
                Float64SpeculateSafeAdd,
                { NodeBase::OPCODE_OF_INT32_ADD as u16 },
                Int32Add,
                { Operation::Add as u8 },
            >(this, node);
            return;
        }
        // Checking both inputs are usually expensive, so we only speculate if one
        // of the inputs is already a safe int. However since truncation happens
        // before phi representation selector, we also speculate if we see a phi.
        if !Self::is_safe_int_input_or_phi(this, &raw mut (*node).base.base.base.base.base, 0)
            && !Self::is_safe_int_input_or_phi(this, &raw mut (*node).base.base.base.base.base, 1)
        {
            // Don't truncate this node.
            NodeBase::overwrite_with_float64_add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        // Speculating truncation.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixinFloat64SpeculateSafeAdd::input_count::<{ INPUT_COUNT_2 }>(
            &raw const (*node).base.base,
        ) as i32
        {
            NodeBase::change_input(
                &raw mut (*node).base.base.base.base.base.base.base,
                i,
                Self::get_speculated_truncated_int32_input(this, &raw mut (*node).base.base.base.base.base, i),
            );
            i += 1;
        }
        NodeBase::overwrite_with_2::<Int32Add, { NodeBase::OPCODE_OF_INT32_ADD as u16 }>(
            &raw mut (*node).base.base.base.base.base.base.base,
        );
    }

    /// The product provably fits the safe-integer range, so the wrapping Int32
    /// multiply matches Number multiplication followed by to_int32 (which is how a
    /// truncatable result is consumed, also erasing the minus-zero distinction).
    /// Above 2^53 the two diverge, since the Number product would round.
    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(this: *mut Self, node: *mut Int32MultiplyWithOverflow) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let product = Range::mul(
            refined_input_range(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
            refined_input_range(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
        );
        if !product.is_safe_int() {
            return;
        }
        if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 18>(
                        shl_4::<StdoutStream, *const PrintNodeBrief>(
                            shl::<StdoutStream, 12>(
                                shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                rt::literal(b"truncating \0"),
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                        ),
                        rt::literal(b" to Int32Multiply\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        NodeBase::overwrite_with_with_new_opcode(
            &raw mut (*node).base.base.base.base.base.base.base,
            Opcode::Int32Multiply,
            optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_nullopt_t(NULLOPT),
        );
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, graph: *mut T);
}

impl Construct<Graph> for TruncationProcessor {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, graph: *mut Graph) { TruncationProcessor::construct(this, graph) }
}

impl<NodeT: Copy, T: Copy> Process_3<NodeT, T> for TruncationProcessor
where
    Self: PreProcessNode<T> + PostProcessNode<T>,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        TruncationProcessor::process::<NodeT, T>(this, node, state)
    }
}

impl GetDeoptFrameForEagerDeopt for TruncationProcessor {
    #[inline(always)]
    unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        TruncationProcessor::get_deopt_frame_for_eager_deopt(this)
    }
}

impl TruncationProcessor {
    pub unsafe fn unwrap_inputs(this: *mut Self, node: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node) {
            'next: {
                let input = NodeBase::input(node, i).node();
                if input.is_null() {
                    break 'next;
                }
                let unwrapped = ValueNode::unwrap_identities(input);
                if unwrapped != input {
                    if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                    shl::<StdoutStream, 5>(
                                        shl_4::<StdoutStream, *const PrintNodeBrief>(
                                            shl::<StdoutStream, 7>(
                                                shl_4::<StdoutStream, *const PrintNodeBrief>(
                                                    shl::<StdoutStream, 5>(
                                                        shl_3::<StdoutStream, i32>(
                                                            shl::<StdoutStream, 18>(
                                                                shl::<StdoutStream, 21>(
                                                                    t.live(),
                                                                    rt::literal(b"[maglev-truncation] \0"),
                                                                ),
                                                                rt::literal(b"unwrapping input \0"),
                                                            ),
                                                            i,
                                                        ),
                                                        rt::literal(b" of \0"),
                                                    ),
                                                    &PrintNodeBrief::new(node),
                                                ),
                                                rt::literal(b" from \0"),
                                            ),
                                            &PrintNodeBrief::new(&raw const (*input).base.base),
                                        ),
                                        rt::literal(b" to \0"),
                                    ),
                                    &PrintNodeBrief::new(&raw const (*unwrapped).base.base),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    NodeBase::change_input(node, i, unwrapped);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerTruncationProcessor::set_current_block(&raw mut (*this).reducer, block);
        (*this).current_node_index = 0;
        BlockProcessResult::Continue
    }

    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerTruncationProcessor::flush_nodes_to_block(&raw mut (*this).reducer);
        BlockProcessResult::Continue
    }
}

pub trait PreProcessNode<T>: Sized {
    unsafe fn pre_process_node(this: *mut TruncationProcessor, node: *mut T, state: *const ProcessingState);
}

impl TruncationProcessor {
    pub unsafe fn pre_process_node(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        if MaglevReducerTruncationProcessor::has_graph_labeller(&raw const (*this).reducer) {
            MaglevReducerTruncationProcessor::set_current_provenance(
                &raw mut (*this).reducer,
                *MaglevGraphLabeller::get_node_provenance(
                    MaglevReducerTruncationProcessor::graph_labeller(&raw const (*this).reducer),
                    node as *const NodeBase,
                ),
            );
        }
        MaglevReducerTruncationProcessor::set_new_node_position(
            &raw mut (*this).reducer,
            BasicBlockPosition::at(ProcessingState::node_index(state)),
        );
        Self::unwrap_inputs(this, node as *mut NodeBase);
    }
}

impl PreProcessNode<Node> for TruncationProcessor {
    #[inline(always)]
    unsafe fn pre_process_node(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        TruncationProcessor::pre_process_node(this, node, state)
    }
}

pub trait PostProcessNode<T>: Sized {
    unsafe fn post_process_node(this: *mut TruncationProcessor, p1: *mut T);
}

impl TruncationProcessor {
    pub unsafe fn post_process_node(this: *mut Self, p1: *mut Node) {}
}

impl PostProcessNode<Node> for TruncationProcessor {
    #[inline(always)]
    unsafe fn post_process_node(this: *mut Self, p1: *mut Node) { TruncationProcessor::post_process_node(this, p1) }
}

impl TruncationProcessor {
    /// Phis are treated differently since they are not stored directly in the
    /// basic block.
    pub unsafe fn pre_process_node_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) {
        Self::unwrap_inputs(this, &raw mut (*node).base.base);
    }

    pub unsafe fn post_process_node_phi(this: *mut Self, p1: *mut Phi) {}

    /// Control nodes are singletons in the basic block.
    pub unsafe fn pre_process_node_control_node(
        this: *mut Self,
        node: *mut ControlNode,
        state: *const ProcessingState,
    ) {
        Self::unwrap_inputs(this, node as *mut NodeBase);
        MaglevReducerTruncationProcessor::set_new_node_position(&raw mut (*this).reducer, BasicBlockPosition::end());
    }
}

impl PreProcessNode<ControlNode> for TruncationProcessor {
    #[inline(always)]
    unsafe fn pre_process_node(this: *mut Self, node: *mut ControlNode, state: *const ProcessingState) {
        TruncationProcessor::pre_process_node_control_node(this, node, state)
    }
}

impl TruncationProcessor {
    pub unsafe fn post_process_node_control_node(this: *mut Self, p1: *mut ControlNode) {}
}

impl PostProcessNode<ControlNode> for TruncationProcessor {
    #[inline(always)]
    unsafe fn post_process_node(this: *mut Self, p1: *mut ControlNode) {
        TruncationProcessor::post_process_node_control_node(this, p1)
    }
}

impl TruncationProcessor {
    pub unsafe fn non_int32_input_count(this: *mut Self, node: *mut ValueNode) -> i32 {
        let mut non_int32_input_count: i32 = 0;
        let mut range = NodeBase::inputs(&raw mut (*node).base.base);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            'next: {
                let input = begin.deref::<Input, 0>();
                let input_node = input.node();
                if !ValueNode::is_int32(input_node) {
                    if NodeBase::is::<{ NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>(
                        &raw const (*input_node).base.base,
                    ) && ValueNode::get_static_range(input_node).is_safe_int()
                    {
                        // We can truncate Float64 constants if they're in the safe integer
                        // range.
                        break 'next;
                    }
                    if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(
                        &raw const (*input_node).base.base,
                    ) {
                        // We can always truncate this safe conversion.
                        break 'next;
                    }
                    non_int32_input_count = non_int32_input_count.wrapping_add(1);
                }
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        non_int32_input_count
    }

    pub unsafe fn convert_inputs_to_float64(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            if ValueNode::is_int32(input) {
                let converted_input = MaglevReducerTruncationProcessor::add_new_node_no_input_conversion_change_int32_to_float64_value_node(&raw mut (*this).reducer, initializer_list::<*mut ValueNode> { __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode, __size: 1 }) as *mut ValueNode;
                if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 5>(
                                    shl_4::<StdoutStream, *const PrintNodeBrief>(
                                        shl::<StdoutStream, 5>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 18>(
                                                    shl::<StdoutStream, 21>(
                                                        t.live(),
                                                        rt::literal(b"[maglev-truncation] \0"),
                                                    ),
                                                    rt::literal(b"converting input \0"),
                                                ),
                                                i,
                                            ),
                                            rt::literal(b" of \0"),
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    rt::literal(b" to \0"),
                                ),
                                &PrintNodeBrief::new(&raw const (*converted_input).base.base),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, converted_input);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn get_truncated_int32_input(this: *mut Self, node: *mut ValueNode, index: i32) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst = NodeBase::try_cast::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>(
            &raw mut (*input).base.base,
        );
        if !f64_cst.is_null() {
            input = Self::get_truncated_int32_constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&raw const (*input).base.base)
        {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        }
        input
    }

    pub unsafe fn get_speculated_truncated_int32_input(
        this: *mut Self,
        node: *mut ValueNode,
        index: i32,
    ) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst = NodeBase::try_cast::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>(
            &raw mut (*input).base.base,
        );
        if !f64_cst.is_null() {
            input = Self::get_truncated_int32_constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(&raw const (*input).base.base)
        {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64 as u16 }>(&raw const (*input).base.base)
        {
            input = MaglevReducerTruncationProcessor::add_new_node_no_input_conversion_8::<
                TruncateUnsafeNumberAsSafeIntToInt32,
            >(
                &raw mut (*this).reducer,
                initializer_list::<*mut ValueNode> {
                    __begin: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size: 1,
                },
            ) as *mut ValueNode;
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>(
            &raw const (*input).base.base,
        ) {
            input = MaglevReducerTruncationProcessor::add_new_node_no_input_conversion_8::<
                TruncateCheckedNumberAsSafeIntToInt32,
            >(
                &raw mut (*this).reducer,
                initializer_list::<*mut ValueNode> {
                    __begin: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size: 1,
                },
            ) as *mut ValueNode;
        } else if ValueNode::is_float64(input) {
            input = MaglevReducerTruncationProcessor::add_new_node_no_input_conversion_8::<
                TruncateFloat64AsSafeIntToInt32,
            >(
                &raw mut (*this).reducer,
                initializer_list::<*mut ValueNode> {
                    __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size: 1,
                },
            ) as *mut ValueNode;
        }
        input
    }

    pub unsafe fn ensure_truncated_int32_inputs(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            let truncated = Self::get_truncated_int32_input(this, node, i);
            if input != truncated {
                if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl_4::<StdoutStream, *const PrintNodeBrief>(
                                shl::<StdoutStream, 5>(
                                    shl_4::<StdoutStream, *const PrintNodeBrief>(
                                        shl::<StdoutStream, 5>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 18>(
                                                    shl::<StdoutStream, 21>(
                                                        t.live(),
                                                        rt::literal(b"[maglev-truncation] \0"),
                                                    ),
                                                    rt::literal(b"truncating input \0"),
                                                ),
                                                i,
                                            ),
                                            rt::literal(b" of \0"),
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    rt::literal(b" to \0"),
                                ),
                                &PrintNodeBrief::new(&raw const (*truncated).base.base),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, truncated);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn process_truncated_conversion(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if Self::non_int32_input_count(this, node) == 0 {
            if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl_4::<StdoutStream, *const PrintNodeBrief>(
                            shl::<StdoutStream, 30>(
                                shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                                rt::literal(b"eliding truncated conversion \0"),
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            NodeBase::overwrite_with_identity_to(
                &raw mut (*node).base.base,
                Self::get_truncated_int32_input(this, node, 0),
            );
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    pub unsafe fn get_truncated_int32_constant(this: *mut Self, constant: f64) -> *mut ValueNode {
        if (*V8_FLAGS.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_3::<StdoutStream, i32>(
                        shl::<StdoutStream, 24>(
                            shl::<StdoutStream, 21>(t.live(), rt::literal(b"[maglev-truncation] \0")),
                            rt::literal(b"created int32 constant \0"),
                        ),
                        double_to_int32(constant),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        MaglevReducerTruncationProcessor::get_int32_constant(&raw mut (*this).reducer, double_to_int32(constant))
            as *mut ValueNode
    }

    pub unsafe fn is_tracing_enabled(this: *mut Self) -> bool {
        MaglevReducerTruncationProcessor::is_tracing_enabled(&raw const (*this).reducer)
    }
}
