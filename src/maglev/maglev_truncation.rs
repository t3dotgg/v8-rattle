// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-truncation.cc, src/maglev/maglev-truncation.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::comparison::op_eq_i32_i32_0;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_OpProperties_1};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_PrintNodeBrief_0, op_shl_StdoutStream_i32_0, op_shl_i8_array_ref,
    op_shl_i8_ptr_ref,
};
use crate::lib::__ranges::transform_view::{op_eq, transform_view, transform_view___iterator};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_ValueNode_ptr_16, base_kInlineSize_d7631};
use crate::src::common::globals::{kMaxSafeIntegerUint64, kMaxUInt32, kMinAdditiveSafeIntegerFeedback};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeBrief};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_ir::{
    ChangeInt32ToFloat64, CheckCacheIndicesNotCleared, ControlNode, Dead, DeoptFrame, DeoptInfo, EagerDeoptInfo,
    FixedInputNodeTMixin_2_eac7, Float64Add, Float64BinaryNode, Float64Constant, Float64Divide, Float64Multiply,
    Float64SpeculateSafeAdd, Float64Subtract, Identity, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd,
    Int32BitwiseOr, Int32BitwiseXor, Int32Divide, Int32Identity_Opcode, Int32Multiply, Int32MultiplyWithOverflow,
    Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow,
    IsCommutativeNode, IsInt32BitwiseBinaryOperationNode, LazyDeoptInfo, MaybeGrowFastElements, Node, NodeBase,
    NodeBase_inputs_Lambda_2206, NodeTMixin, NodeTMixin_5750, NodeTMixin_b4fb, OpProperties, Opcode, OpcodeToString,
    Phi, ReduceInterruptBudgetForLoop, ReturnedValue, TruncateFloat64ToInt32, TruncateHoleyFloat64ToInt32,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32, UpdateJSArrayLength, ValueNode, maglev_kInputCount_cfd34, opcode,
    value_representation,
};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_TruncationProcessor};
use crate::src::numbers::conversions::DoubleToInt32;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2057;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_f401;

impl TruncationProcessor {
    pub unsafe fn UnwrapInputs(this: *mut Self, node: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node) {
            'next: {
                let input = NodeBase::input(node, i).node();
                if input.is_null() {
                    break 'next;
                }
                let unwrapped = ValueNode::UnwrapIdentities(input);
                if unwrapped != input {
                    if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                        {
                            rt::temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    op_shl_i8_array_ref::<StdoutStream, 5>(
                                        op_shl_StdoutStream_PrintNodeBrief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 7>(
                                                op_shl_StdoutStream_PrintNodeBrief_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 5>(
                                                        op_shl_StdoutStream_i32_0(
                                                            op_shl_i8_array_ref::<StdoutStream, 18>(
                                                                op_shl_i8_array_ref::<StdoutStream, 21>(
                                                                    t_1.live(),
                                                                    c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                                                ),
                                                                c"unwrapping input ".as_ptr() as *const [i8; 18],
                                                            ),
                                                            i,
                                                        ),
                                                        c" of ".as_ptr() as *const [i8; 5],
                                                    ),
                                                    &PrintNodeBrief::new(node),
                                                ),
                                                c" from ".as_ptr() as *const [i8; 7],
                                            ),
                                            &PrintNodeBrief::new(&raw const (*input).base.base),
                                        ),
                                        c" to ".as_ptr() as *const [i8; 5],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*unwrapped).base.base),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    NodeBase::change_input(node, i, unwrapped);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_TruncationProcessor::set_current_block(&raw mut (*this).reducer_, block);
        (*this).current_node_index_ = 0;
        block_process_result::kContinue
    }

    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_TruncationProcessor::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    pub unsafe fn PreProcessNode_Node_ptr(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        if MaglevReducer_TruncationProcessor::has_graph_labeller(&raw const (*this).reducer_) {
            MaglevReducer_TruncationProcessor::SetCurrentProvenance(
                &raw mut (*this).reducer_,
                *MaglevGraphLabeller::GetNodeProvenance(
                    MaglevReducer_TruncationProcessor::graph_labeller(&raw const (*this).reducer_),
                    node as *const NodeBase,
                ),
            );
        }
        MaglevReducer_TruncationProcessor::SetNewNodePosition(
            &raw mut (*this).reducer_,
            BasicBlockPosition::At(ProcessingState::node_index(state)),
        );
        Self::UnwrapInputs(this, node as *mut NodeBase);
    }

    pub unsafe fn PostProcessNode_Node_ptr(this: *mut Self, p1: *mut Node) {}

    /// Phis are treated differently since they are not stored directly in the
    /// basic block.
    pub unsafe fn PreProcessNode(this: *mut Self, node: *mut Phi, state: *const ProcessingState) {
        Self::UnwrapInputs(this, &raw mut (*node).base.base);
    }

    pub unsafe fn PostProcessNode(this: *mut Self, p1: *mut Phi) {}

    /// Control nodes are singletons in the basic block.
    pub unsafe fn PreProcessNode_ControlNode_ptr(
        this: *mut Self,
        node: *mut ControlNode,
        state: *const ProcessingState,
    ) {
        Self::UnwrapInputs(this, node as *mut NodeBase);
        MaglevReducer_TruncationProcessor::SetNewNodePosition(&raw mut (*this).reducer_, BasicBlockPosition::End());
    }

    pub unsafe fn PostProcessNode_ControlNode_ptr(this: *mut Self, p1: *mut ControlNode) {}

    pub unsafe fn NonInt32InputCount(this: *mut Self, node: *mut ValueNode) -> i32 {
        let mut non_int32_input_count: i32 = 0;
        let mut range_1 = NodeBase::inputs(&raw mut (*node).base.base);
        let mut begin_1 = transform_view::<NodeBase_inputs_Lambda_2206>::begin(&raw mut range_1);
        let end_1 = transform_view::<NodeBase_inputs_Lambda_2206>::end(&raw mut range_1);
        while !op_eq::<NodeBase_inputs_Lambda_2206>(begin_1, end_1) {
            'next: {
                let input = begin_1.ranges_op_deref_const_27c54();
                let input_node = input.node();
                if !ValueNode::is_int32(input_node) {
                    if NodeBase::Is::<{ NodeBase::opcode_of_Float64Constant }>(&raw const (*input_node).base.base)
                        && ValueNode::GetStaticRange(input_node).IsSafeInt()
                    {
                        // We can truncate Float64 constants if they're in the safe integer
                        // range.
                        break 'next;
                    }
                    if NodeBase::Is::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*input_node).base.base)
                    {
                        // We can always truncate this safe conversion.
                        break 'next;
                    }
                    non_int32_input_count = non_int32_input_count.wrapping_add(1);
                }
            }
            transform_view___iterator::<NodeBase_inputs_Lambda_2206>::op_inc(&raw mut begin_1);
        }
        non_int32_input_count
    }

    pub unsafe fn ConvertInputsToFloat64(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            if ValueNode::is_int32(input) {
                let converted_input = MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion(
                    &raw mut (*this).reducer_,
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode;
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 5>(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        op_shl_i8_array_ref::<StdoutStream, 5>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 18>(
                                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                                        t_1.live(),
                                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                                    ),
                                                    c"converting input ".as_ptr() as *const [i8; 18],
                                                ),
                                                i,
                                            ),
                                            c" of ".as_ptr() as *const [i8; 5],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                &PrintNodeBrief::new(&raw const (*converted_input).base.base),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, converted_input);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetTruncatedInt32Input(this: *mut Self, node: *mut ValueNode, index: i32) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst =
            NodeBase::TryCast::<Float64Constant, { NodeBase::opcode_of_Float64Constant }>(&raw mut (*input).base.base);
        if !f64_cst.is_null() {
            input = Self::GetTruncatedInt32Constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::Is::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*input).base.base) {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        }
        input
    }

    pub unsafe fn GetSpeculatedTruncatedInt32Input(
        this: *mut Self,
        node: *mut ValueNode,
        index: i32,
    ) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst =
            NodeBase::TryCast::<Float64Constant, { NodeBase::opcode_of_Float64Constant }>(&raw mut (*input).base.base);
        if !f64_cst.is_null() {
            input = Self::GetTruncatedInt32Constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::Is::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*input).base.base) {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        } else if NodeBase::Is::<{ NodeBase::opcode_of_UnsafeNumberToFloat64 }>(&raw const (*input).base.base) {
            input = MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_7e40(
                &raw mut (*this).reducer_,
                initializer_list::<*mut ValueNode> {
                    __begin_: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size_: 1,
                },
            ) as *mut ValueNode;
        } else if NodeBase::Is::<{ NodeBase::opcode_of_CheckedNumberToFloat64 }>(&raw const (*input).base.base) {
            input = MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_df2c(
                &raw mut (*this).reducer_,
                initializer_list::<*mut ValueNode> {
                    __begin_: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size_: 1,
                },
            ) as *mut ValueNode;
        } else if ValueNode::is_float64(input) {
            input = MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_TruncateFloat64AsSafeIntToInt32(
                &raw mut (*this).reducer_,
                initializer_list::<*mut ValueNode> {
                    __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size_: 1,
                },
            ) as *mut ValueNode;
        }
        input
    }

    pub unsafe fn EnsureTruncatedInt32Inputs(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            let truncated = Self::GetTruncatedInt32Input(this, node, i);
            if input != truncated {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 5>(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        op_shl_i8_array_ref::<StdoutStream, 5>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 18>(
                                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                                        t_1.live(),
                                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                                    ),
                                                    c"truncating input ".as_ptr() as *const [i8; 18],
                                                ),
                                                i,
                                            ),
                                            c" of ".as_ptr() as *const [i8; 5],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                &PrintNodeBrief::new(&raw const (*truncated).base.base),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, truncated);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ProcessTruncatedConversion(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if Self::NonInt32InputCount(this, node) == 0 {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_PrintNodeBrief_0(
                            op_shl_i8_array_ref::<StdoutStream, 30>(
                                op_shl_i8_array_ref::<StdoutStream, 21>(
                                    t_1.live(),
                                    c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                ),
                                c"eliding truncated conversion ".as_ptr() as *const [i8; 30],
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            NodeBase::OverwriteWithIdentityTo(&raw mut (*node).base.base, Self::GetTruncatedInt32Input(this, node, 0));
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    pub unsafe fn GetTruncatedInt32Constant(this: *mut Self, constant: f64) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_i32_0(
                        op_shl_i8_array_ref::<StdoutStream, 24>(
                            op_shl_i8_array_ref::<StdoutStream, 21>(
                                t_1.live(),
                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                            ),
                            c"created int32 constant ".as_ptr() as *const [i8; 24],
                        ),
                        DoubleToInt32(constant),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        MaglevReducer_TruncationProcessor::GetInt32Constant(&raw mut (*this).reducer_, DoubleToInt32(constant))
            as *mut ValueNode
    }

    pub unsafe fn is_tracing_enabled(this: *mut Self) -> bool {
        MaglevReducer_TruncationProcessor::is_tracing_enabled(&raw const (*this).reducer_)
    }
}

/// Truncating an operation to Int32 replaces a rounded Number result by an
/// exact wrapping one, so it is only value equivalent while every intermediate
/// it is computed from stays exactly representable as a double. One past
/// Number.MAX_SAFE_INTEGER: 2^53 is still exactly representable.
pub const kMaxExactlyRepresentableValue: isize = kMaxSafeIntegerUint64 as isize + 1;

pub const kMaxSaturatedValue: isize = kMaxExactlyRepresentableValue + 1;

#[inline]
pub unsafe fn RefinedInputRange(mut node: *mut ValueNode) -> Range {
    node = ValueNode::UnwrapIdentities(node);
    let mut refined = Range::All();
    match NodeBase::opcode(&raw const (*node).base.base) {
        opcode::kInt32BitwiseAnd => {
            for i in 0..2i32 {
                let mut mask = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, i);
                if mask.__Cr_to_bool_const_b2e93()
                    && *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut mask) >= 0
                {
                    refined =
                        Range::new_isize(0, *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut mask) as isize);
                    break;
                }
            }
        }
        opcode::kInt32ShiftRight => {
            let mut shift = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, 1);
            if shift.__Cr_to_bool_const_b2e93() {
                let s = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut shift) & 0x1f;
                refined = Range::new_isize(
                    ((-2147483647i32).wrapping_sub(1) as isize).wrapping_shr(s as u32),
                    2147483647isize.wrapping_shr(s as u32),
                );
            }
        }
        opcode::kInt32ShiftRightLogical => {
            let mut shift = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, 1);
            if shift.__Cr_to_bool_const_b2e93() {
                let s = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut shift) & 0x1f;
                refined = Range::new_isize(0, 4294967295isize.wrapping_shr(s as u32));
            }
        }
        _ => {}
    }
    Range::Intersect(refined, ValueNode::GetStaticRange(node))
}

#[inline]
pub unsafe fn GetMaxExactValueOfRange(range: Range) -> isize {
    if range.is_empty() {
        return kMaxSaturatedValue;
    }
    let mut min = Range::min(&raw const range);
    let mut max = Range::max(&raw const range);
    if !min.base.base.base.base.base.__Cr_has_value_const_bef97()
        || !max.base.base.base.base.base.__Cr_has_value_const_bef97()
    {
        return kMaxSaturatedValue;
    }
    if *__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut min) < -kMaxExactlyRepresentableValue
        || *__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut max) > kMaxExactlyRepresentableValue
    {
        return kMaxSaturatedValue;
    }
    (*__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut min))
        .wrapping_neg()
        .max(*__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut max))
}

#[inline]
pub unsafe fn IsAdditiveOperation(opcode: Opcode) -> bool {
    match opcode {
        opcode::kFloat64Add
        | opcode::kFloat64Subtract
        | opcode::kFloat64SpeculateSafeAdd
        | opcode::kInt32Add
        | opcode::kInt32Subtract
        | opcode::kInt32AddWithOverflow
        | opcode::kInt32SubtractWithOverflow => true,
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
    /// Memoised GetMaxExactValue of every node it has been asked about.
    pub max_exact_value_: ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq,
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq::internal_dtor_699f9(&raw mut (*this).max_exact_value_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq::internal_ctor_Zone_ptr_usize_424a4(
            &raw mut (*this).max_exact_value_,
            Graph::zone(graph),
            0,
        );
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_565f7<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_f87dd<NodeT: Copy, T: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<T, NodeT>::opcode::<N>(node as *const NodeTMixin<T, NodeT>)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_3215b<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_ref_118_55d87::<NodeT>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_133::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_01269<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_26343<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_959a3::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_23785<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_ref_118_55d87::<NodeT>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_133::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_9385f<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_e3eb5<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            if Self::GetMaxExactValue(this, node as *mut ValueNode) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(node as *mut ValueNode, false);
                Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_55937<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_68611<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            if Self::GetMaxExactValue(this, node as *mut ValueNode) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(node as *mut ValueNode, false);
                Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_919b5<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_ref_118_55d87::<NodeT>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_133::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_15b2d<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_121_3d331<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_b9441::<NodeT>(this, node);
        process_result::kContinue
    }

    /// Non-value nodes.
    #[inline]
    pub unsafe fn maglev_Process_T_179_6330d<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_097af<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_c9f65<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_65673<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_dfa49::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_183::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_8f565<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_dfa49::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_183::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_7adc9<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_dfa49::<NodeT>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_183::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_0776f<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_ref_118_efe9d::<NodeT>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_188::<NodeT> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_10aa9<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_82a3b::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_cf1c1<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_b9441::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_179_65c51<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_959a3::<NodeT>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_43ac3<NodeT: Copy, const I: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, I).node(), false);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_f0171<
        NodeT: Copy,
        const I: i32,
        const N: i32,
    >(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, I).node(), false);
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_43ac3::<NodeT, N>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_65e79<NodeT: Copy, const N: i32>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_43ac3::<NodeT, N>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_c8cf5<
        NodeT: Copy,
        const N: i32,
        const M: i32,
    >(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_f0171::<NodeT, N, M>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_3b769<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_35455::<NodeT>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_35455<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, 1).node(), false);
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_f0171::<NodeT, 2, 3>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_43ac3::<NodeT, 0>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32Inputs_T_351_c6c27<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_f0171::<NodeT, 0, 1>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32Inputs_T_351_959a3<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_65e79::<NodeT, 1>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32Inputs_T_351_b9441<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_c8cf5::<NodeT, 1, 2>(this, node);
    }

    #[inline]
    pub unsafe fn maglev_UnsetCanTruncateToInt32Inputs_T_351_82a3b<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_3b769::<NodeT>(this, node);
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_be42b::<MaybeGrowFastElements>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_128::<MaybeGrowFastElements> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b4fb::opcode::<{ NodeBase::opcode_of_MaybeGrowFastElements }>(
            node as *const NodeTMixin_b4fb,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::UnsetCanTruncateToInt32Inputs_MaybeGrowFastElements(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5750::opcode::<{ NodeBase::opcode_of_UpdateJSArrayLength }>(
            node as *const NodeTMixin_5750,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        Self::UnsetCanTruncateToInt32Inputs_UpdateJSArrayLength(this, node);
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Lambda_128<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessor_Process_Lambda_128<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Lambda_133<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessor_Process_Lambda_133<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64_ptr(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base) {
            Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_c92df::<ChangeInt32ToFloat64>(this, node);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_dfa49::<CheckCacheIndicesNotCleared>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_183::<CheckCacheIndicesNotCleared> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        Self::maglev_UnsetCanTruncateToInt32Inputs_T_351_959a3::<CheckCacheIndicesNotCleared>(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_ref_108_dfa49::<ReduceInterruptBudgetForLoop>(
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_183::<ReduceInterruptBudgetForLoop> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_ref_118_efe9d::<ReduceInterruptBudgetForLoop>(
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            &mut PropagateTruncationProcessor_Process_Lambda_188::<ReduceInterruptBudgetForLoop> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Lambda_183<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessor_Process_Lambda_183<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Lambda_188<NodeT> {
    pub this_: *mut PropagateTruncationProcessor,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PropagateTruncationProcessor_Process_Lambda_188<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn Process_Identity_ptr(this: *mut Self, node: *mut Identity) -> ProcessResult {
        Self::ProcessSingleInputSpecialNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue_ptr(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        Self::ProcessSingleInputSpecialNode(this, &raw mut (*node).base.base)
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Dead) -> ProcessResult { process_result::kContinue }

    // TODO(victorgomes): We can only truncate CheckedHoleyFloat64ToInt32
    // inputs if we statically know they are in Int32 range.

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UnwrapForTruncation(mut node: *mut ValueNode) -> *mut ValueNode {
        node = ValueNode::UnwrapIdentities(node);
        if NodeBase::Is::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*node).base.base) {
            return ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*node).base.base, 0));
        }
        node
    }

    #[inline]
    pub unsafe fn IsTruncatableAdditiveOperation(node: *mut ValueNode) -> bool {
        ValueNode::can_truncate_to_int32(node) && IsAdditiveOperation(NodeBase::opcode(&raw const (*node).base.base))
    }

    /// Largest absolute value an input can hold, as an operand of `user_opcode`.
    #[inline]
    pub unsafe fn GetMaxExactInputValue(user_opcode: Opcode, mut node: *mut ValueNode) -> isize {
        node = Self::UnwrapForTruncation(node);
        let constant =
            NodeBase::TryCast::<Float64Constant, { NodeBase::opcode_of_Float64Constant }>(&raw mut (*node).base.base);
        if !constant.is_null() {
            return GetMaxExactValueOfRange(ValueNode::GetStaticRange(constant as *const ValueNode));
        }
        // A multiply this pass truncates keeps only the low 32 bits of a product
        // that its own safe integer check bounds by 2^53, so charge the product.
        if (NodeBase::opcode(&raw const (*node).base.base) == opcode::kInt32MultiplyWithOverflow
            || NodeBase::opcode(&raw const (*node).base.base) == opcode::kFloat64Multiply)
            && ValueNode::can_truncate_to_int32(node)
        {
            return GetMaxExactValueOfRange(Range::Mul(
                RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base, 0)),
                RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base, 1)),
            ));
        }
        if ValueNode::is_int32(node) || ValueNode::is_uint32(node) {
            return kMaxUInt32 as isize;
        }
        // An operand the pass leaves untruncated has nothing truncated below it
        // either, since refusing a node also refuses everything it is computed
        // from, so its static range still describes the value it holds.
        let mut max_abs_value = GetMaxExactValueOfRange(ValueNode::GetStaticRange(node));
        if user_opcode == opcode::kFloat64SpeculateSafeAdd {
            // Speculative truncation reaches a Float64 operand through a conversion
            // that range checks it against the additive safe integer feedback range,
            // so that check bounds it too.
            max_abs_value = max_abs_value.min(-kMinAdditiveSafeIntegerFeedback);
        }
        max_abs_value
    }

    /// Largest absolute value this node can reach before truncation wraps it.
    /// Addition composes linearly, so looking through every truncatable
    /// addition down to the operands they are built from, and summing those,
    /// bounds the whole subgraph and with it every intermediate the pass never
    /// checks.
    #[inline]
    pub unsafe fn GetMaxExactValue(this: *mut Self, root: *mut ValueNode) -> isize {
        // Anything above the largest exactly representable value is
        // indistinguishable for our purposes, so saturate there rather than risk
        // overflowing the sum.
        let add_saturated = PropagateTruncationProcessor_GetMaxExactValue_Lambda { _empty: 0 };
        // The additions walked here are acyclic: a value cycle passes through a
        // Phi, and a Phi is not an additive operation, so it ends the walk as an
        // operand.
        rt::local!(stack, SmallVector_ValueNode_ptr_16);
        SmallVector_ValueNode_ptr_16::base_ctor_T_T_d881b::<{ base_kInlineSize_d7631 }>(
            stack,
            initializer_list::<*mut ValueNode> {
                __begin_: &[root] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
            rt::zeroed!(allocator<*mut ValueNode>),
        );
        let _stack = rt::guard(stack);
        while !SmallVector_ValueNode_ptr_16::empty(stack) {
            let mut node = *SmallVector_ValueNode_ptr_16::back(stack);
            if raw_hash_set_f401::container_internal_contains_T_const_3528_22b05(
                &raw const (*this).max_exact_value_.base.base.base,
                &raw const node,
            ) {
                SmallVector_ValueNode_ptr_16::base_pop_back_usize_7af63(stack, 1);
                continue;
            }
            // Resolve first: queue up every operand still missing a bound, and come
            // back to this node once they all have one.
            let mut has_pending_input = false;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::UnwrapForTruncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                if Self::IsTruncatableAdditiveOperation(input)
                    && !raw_hash_set_f401::container_internal_contains_T_const_3528_22b05(
                        &raw const (*this).max_exact_value_.base.base.base,
                        &raw const input,
                    )
                {
                    SmallVector_ValueNode_ptr_16::push_back(stack, input);
                    has_pending_input = true;
                }
                i = i.wrapping_add(1);
            }
            if has_pending_input {
                continue;
            }
            // Every operand is bounded now, so this node's bound is their sum.
            let mut max_abs_value: isize = 0;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::UnwrapForTruncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                max_abs_value = PropagateTruncationProcessor_GetMaxExactValue_Lambda::call(
                    &raw const add_saturated,
                    max_abs_value,
                    if Self::IsTruncatableAdditiveOperation(input) {
                        *raw_hash_map_2057::at(&raw mut (*this).max_exact_value_.base.base, &raw const input)
                    } else {
                        Self::GetMaxExactInputValue(NodeBase::opcode(&raw const (*node).base.base), input)
                    },
                );
                i = i.wrapping_add(1);
            }
            SmallVector_ValueNode_ptr_16::base_pop_back_usize_7af63(stack, 1);
            raw_hash_set_f401::emplace_ValueNode_ptr_ref_isize_ref_0(
                &raw mut (*this).max_exact_value_.base.base.base,
                &raw mut node,
                &raw mut max_abs_value,
            );
        }
        *raw_hash_map_2057::at(&raw mut (*this).max_exact_value_.base.base, &raw const root)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_GetMaxExactValue_Lambda {
    pub _empty: u8,
}

impl PropagateTruncationProcessor_GetMaxExactValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: isize, b: isize) -> isize {
        if a > kMaxExactlyRepresentableValue.wrapping_sub(b) {
            return kMaxSaturatedValue;
        }
        a.wrapping_add(b)
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_0(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_c8cf5::<MaybeGrowFastElements, 2, 3>(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_0(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(node as *mut NodeBase, 0).node(), false);
        Self::maglev_UnsetCanTruncateToInt32ForFixedInputNodes_T_340_65e79::<UpdateJSArrayLength, 2>(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_0(this, node);
    }

    #[inline]
    pub unsafe fn ProcessSingleInputSpecialNode(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(node) {
            let input_node = NodeBase::input_node(&raw mut (*node).base.base, 0);
            if ValueNode::value_representation(input_node) != value_representation::kTagged {
                ValueNode::set_can_truncate_to_int32(input_node, false);
            }
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForDeoptFrameInput(this: *mut Self, node: *mut ValueNode) {
        // TODO(victorgomes): Technically if node is in the int32 range, this use
        // would still allow truncation.
        if !ValueNode::is_tagged(node) {
            ValueNode::set_can_truncate_to_int32(node, false);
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
    pub reducer_: MaglevReducer_TruncationProcessor,
    pub current_node_index_: i32,
    pub current_node_: *mut NodeBase,
}

impl TruncationProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevReducer_TruncationProcessor::dtor(&raw mut (*this).reducer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        MaglevReducer_TruncationProcessor::ctor(
            &raw mut (*this).reducer_,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).current_node_index_ = 0;
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_398_dddf1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, node as *mut ControlNode, state);
        Self::PostProcessNode_ControlNode_ptr(this, node as *mut ControlNode);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_398_40355<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp<InputNodeT: Copy, const N: u16, NodeT: Copy, const M: u8>(
        this: *mut Self,
        node: *mut InputNodeT,
    ) {
        if !ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, node as *mut ValueNode);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, node as *mut ValueNode);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_ptr_ref::<StdoutStream>(
                                op_shl_i8_array_ref::<StdoutStream, 5>(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        op_shl_i8_array_ref::<StdoutStream, 12>(
                                            op_shl_i8_array_ref::<StdoutStream, 21>(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(node as *const NodeBase),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(N),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::maglev_OverwriteWith_2355_4c74f::<NodeT, N>(node as *mut NodeBase);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, node as *mut ValueNode);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode::<InputNodeT, M>::set_range(
                    node as *mut Float64BinaryNode<InputNodeT, M>,
                    Range::All(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessInt32ArithmeticOperationWithOverflow<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) {
        if !ValueNode::can_truncate_to_int32(node as *const ValueNode) {
            return;
        }
        if NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::opcode::<N>(
            node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
        ) == opcode::kInt32AddWithOverflow
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 13>(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 12>(
                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                        t_1.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            c" to Int32Add".as_ptr() as *const [i8; 13],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            NodeBase::OverwriteWith_Opcode(
                node as *mut NodeBase,
                opcode::kInt32Add,
                __Cr_optional_695cf::<OpProperties, __optional_move_base_OpProperties_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            );
        } else {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 18>(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 12>(
                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            c" to Int32Subtract".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            NodeBase::OverwriteWith_Opcode(
                node as *mut NodeBase,
                opcode::kInt32Subtract,
                __Cr_optional_695cf::<OpProperties, __optional_move_base_OpProperties_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            );
        }
        // TODO(marja): To support Int32DivideWithOverflow, we need to be able to
        // reason about ranges.
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation<NodeT: Copy, const N: u16>(
        this: *mut Self,
        node: *mut NodeT,
    ) -> ProcessResult {
        if IsCommutativeNode(N) {
            let left = NodeBase::TryGetInt32ConstantInput(node as *mut NodeBase, 0);
            if left.__Cr_to_bool_const_b2e93() && op_eq_i32_i32_0(&raw const left, &Int32Identity_Opcode(N)) {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 17>(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    op_shl_i8_array_ref::<StdoutStream, 18>(
                                        op_shl_i8_array_ref::<StdoutStream, 21>(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(node as *const NodeBase),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::OverwriteWithIdentityTo(
                    node as *mut NodeBase,
                    NodeBase::input_node(node as *mut NodeBase, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(node as *mut NodeBase, 1);
        if right.__Cr_to_bool_const_b2e93() && op_eq_i32_i32_0(&raw const right, &Int32Identity_Opcode(N)) {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 18>(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 18>(
                                    op_shl_i8_array_ref::<StdoutStream, 21>(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(node as *const NodeBase),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            NodeBase::OverwriteWithIdentityTo(node as *mut NodeBase, NodeBase::input_node(node as *mut NodeBase, 0));
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode(this, node, state);
        Self::PostProcessNode(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Float64Add, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp::<Float64Add, { NodeBase::opcode_of_Int32Add }, Int32Add, 0>(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp::<Float64Subtract, { NodeBase::opcode_of_Int32Subtract }, Int32Subtract, 1>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp::<Float64Multiply, { NodeBase::opcode_of_Int32Multiply }, Int32Multiply, 2>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide_ptr(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp::<Float64Divide, { NodeBase::opcode_of_Int32Divide }, Int32Divide, 3>(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32ArithmeticOperationWithOverflow::<
            Int32AddWithOverflow,
            { NodeBase::opcode_of_Int32AddWithOverflow },
        >(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32ArithmeticOperationWithOverflow::<
            Int32SubtractWithOverflow,
            { NodeBase::opcode_of_Int32SubtractWithOverflow },
        >(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32MultiplyWithOverflow(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<Int32BitwiseAnd, { NodeBase::opcode_of_Int32BitwiseAnd }>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<Int32BitwiseOr, { NodeBase::opcode_of_Int32BitwiseOr }>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<Int32ShiftLeft, { NodeBase::opcode_of_Int32ShiftLeft }>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<Int32BitwiseXor, { NodeBase::opcode_of_Int32BitwiseXor }>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<Int32ShiftRight, { NodeBase::opcode_of_Int32ShiftRight }>(
            this, node,
        );
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation::<
            Int32ShiftRightLogical,
            { NodeBase::opcode_of_Int32ShiftRightLogical },
        >(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64SpeculateSafeAdd(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame {
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase {
        rt::check!(!(*this).current_node_.is_null(), V8_Fatal, c"(current_node_) != nullptr");
        (*this).current_node_
    }

    #[inline]
    pub unsafe fn IsSafeIntInputOrPhi(this: *mut Self, node: *mut ValueNode, index: i32) -> bool {
        let input = NodeBase::input_node(&raw mut (*node).base.base, index);
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(&raw const (*input).base.base) {
            return true;
        }
        if NodeBase::is_conversion(&raw const (*input).base.base) {
            return Self::IsSafeIntInputOrPhi(this, input, 0);
        }
        ValueNode::GetStaticRange(input).IsSafeInt()
    }

    #[inline]
    pub unsafe fn ProcessFloat64SpeculateSafeAdd(this: *mut Self, node: *mut Float64SpeculateSafeAdd) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            // Don't truncate this node.
            NodeBase::OverwriteWith_Float64Add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        if Float64BinaryNode::<Float64SpeculateSafeAdd, 0>::range(
            node as *const Float64BinaryNode<Float64SpeculateSafeAdd, 0>,
        )
        .IsSafeInt()
        {
            // Non-speculating truncation.
            Self::ProcessFloat64BinaryOp::<Float64SpeculateSafeAdd, { NodeBase::opcode_of_Int32Add }, Int32Add, 0>(
                this, node,
            );
            return;
        }
        // Checking both inputs are usually expensive, so we only speculate if one
        // of the inputs is already a safe int. However since truncation happens
        // before phi representation selector, we also speculate if we see a phi.
        if !Self::IsSafeIntInputOrPhi(this, &raw mut (*node).base.base.base.base.base, 0)
            && !Self::IsSafeIntInputOrPhi(this, &raw mut (*node).base.base.base.base.base, 1)
        {
            // Don't truncate this node.
            NodeBase::OverwriteWith_Float64Add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        // Speculating truncation.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_2_eac7::input_count::<{ maglev_kInputCount_cfd34 }>(&raw const (*node).base.base)
            as i32
        {
            NodeBase::change_input(
                &raw mut (*node).base.base.base.base.base.base.base,
                i,
                Self::GetSpeculatedTruncatedInt32Input(this, &raw mut (*node).base.base.base.base.base, i),
            );
            i = i.wrapping_add(1);
        }
        NodeBase::maglev_OverwriteWith_2355_4c74f::<Int32Add, { NodeBase::opcode_of_Int32Add }>(
            &raw mut (*node).base.base.base.base.base.base.base,
        );
    }

    /// The product provably fits the safe-integer range, so the wrapping Int32
    /// multiply matches Number multiplication followed by ToInt32 (which is how a
    /// truncatable result is consumed, also erasing the minus-zero distinction).
    /// Above 2^53 the two diverge, since the Number product would round.
    #[inline]
    pub unsafe fn ProcessInt32MultiplyWithOverflow(this: *mut Self, node: *mut Int32MultiplyWithOverflow) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let product = Range::Mul(
            RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
            RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
        );
        if !product.IsSafeInt() {
            return;
        }
        if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 18>(
                        op_shl_StdoutStream_PrintNodeBrief_0(
                            op_shl_i8_array_ref::<StdoutStream, 12>(
                                op_shl_i8_array_ref::<StdoutStream, 21>(
                                    t_1.live(),
                                    c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                ),
                                c"truncating ".as_ptr() as *const [i8; 12],
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                        ),
                        c" to Int32Multiply".as_ptr() as *const [i8; 18],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        NodeBase::OverwriteWith_Opcode(
            &raw mut (*node).base.base.base.base.base.base.base,
            opcode::kInt32Multiply,
            __Cr_optional_695cf::<OpProperties, __optional_move_base_OpProperties_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        );
    }
}
