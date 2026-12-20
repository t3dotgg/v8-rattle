// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-analysis.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_PrintNodeBrief_0, op_shl_StdoutStream_Range_0, op_shl_i8_array_ref,
    op_shl_u32_ref,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{
    ThreadedListBase_LessEqualConstraint_EmptyBase, ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_,
    ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_,
};
use crate::src::base::vector::{Vector_HAMT_ValueNode_ptr_Range, base_Vector_02473};
use crate::src::common::globals::{kMaxUInt16, kMaxUInt8};
use crate::src::common::operation::operation;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::hamt::{HAMT, HAMT_Iterator_};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{PrintNodeBrief, op_shl_PrintNodeBrief_ref};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    BranchControlNode, BranchIfInt32Compare, BuiltinStringPrototypeCharCodeOrCodePointAt, CheckedSmiSizedInt32,
    CheckedSmiUntag, ControlNode, ExceptionHandlerInfo, Float64Add, Float64Multiply, Float64SpeculateSafeAdd,
    Float64Subtract, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseOr, Int32BitwiseXor, Int32Decrement,
    Int32DecrementWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply,
    Int32MultiplyWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, IsConstantNode, JumpLoop, LoadFixedArrayElement, LoadTaggedField,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, NodeBase, Phi,
    UnconditionalControlNode, UnsafeSmiUntag, ValueNode, is_array_length, load_type, opcode,
};
use crate::src::maglev::maglev_node_type::node_type;
use crate::src::maglev::maglev_range::{Range, op_shl};
use crate::src::objects::elements_kind::{ElementsKind, UINT16_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS};
use crate::src::objects::string::String_;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessEqualConstraint {
    pub lhs_: *mut ValueNode,
    pub rhs_: *mut ValueNode,
    pub next_: *mut LessEqualConstraint,
}

impl LessEqualConstraint {
    #[inline]
    pub unsafe fn new(lhs: *mut ValueNode, rhs: *mut ValueNode) -> Self {
        Self { lhs_: lhs, rhs_: rhs, next_: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn is(this: *mut Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        (*this).lhs_ == lhs && (*this).rhs_ == rhs
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges {
    pub graph_: *mut Graph,
    pub block_states_: base_Vector_02473<u8>,
    pub ranges_: Vector_HAMT_ValueNode_ptr_Range,
    /// This is a very naive way to avoid CheckInt32Condition after a
    /// BranchIfInt32Compare(LessThan).
    pub less_equals_: base_Vector_02473<ThreadedListBase_LessEqualConstraint_EmptyBase>,
}

impl NodeRanges {
    #[inline]
    pub unsafe fn new(graph: *mut Graph) -> Self {
        Self {
            graph_: graph,
            block_states_: Zone::NewVector_BlockState_BlockState_array(
                Graph::zone(graph),
                Graph::max_block_id(graph) as usize,
                node_ranges_block_state::kUninitialized,
            ),
            ranges_: Zone::NewVector_8249(Graph::zone(graph), Graph::max_block_id(graph) as usize),
            less_equals_: Zone::NewVector_2fd3(Graph::zone(graph), Graph::max_block_id(graph) as usize),
        }
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode) -> Range {
        if !Self::IsBlockTracked(this, block) {
            return ValueNode::GetStaticRange(node);
        }
        let map = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let range = HAMT::<*mut ValueNode, Range>::find_ValueNode_ptr_ref(map, &raw const node);
        if range.is_null() {
            return ValueNode::GetStaticRange(node);
        }
        *range
    }

    #[inline]
    pub unsafe fn InitializeRangeIfMissing(
        this: *mut Self,
        block: *mut BasicBlock,
        node: *mut ValueNode,
        range: Range,
    ) {
        let map = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        if HAMT::<*mut ValueNode, Range>::find_ValueNode_ptr_ref(map, &raw const node).is_null() {
            *map = HAMT::<*mut ValueNode, Range>::insert_ValueNode_ptr(map, Self::zone(this), node, range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 33>(
                                                t_1.live(),
                                                c"[ranges] Initializing in Block b".as_ptr() as *const [i8; 33],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn UnionUpdate(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, range: Range) {
        let map = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let current_range = HAMT::<*mut ValueNode, Range>::find_ValueNode_ptr_ref(map, &raw const node);
        if current_range.is_null() {
            *map = HAMT::<*mut ValueNode, Range>::insert_ValueNode_ptr(map, Self::zone(this), node, range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 27>(
                                                t_1.live(),
                                                c"[ranges] Adding to Block b".as_ptr() as *const [i8; 27],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
        } else {
            let new_range = Range::Union(*current_range, range);
            *map = HAMT::<*mut ValueNode, Range>::insert_ValueNode_ptr(map, Self::zone(this), node, new_range);
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 6>(
                                op_shl_StdoutStream_Range_0(
                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                        op_shl_StdoutStream_PrintNodeBrief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_u32_ref::<StdoutStream>(
                                                    op_shl_i8_array_ref::<StdoutStream, 33>(
                                                        t_2.live(),
                                                        c"[ranges] Union update in Block b".as_ptr() as *const [i8; 33],
                                                    ),
                                                    BasicBlock::id(block),
                                                ),
                                                c": ".as_ptr() as *const [i8; 3],
                                            ),
                                            &PrintNodeBrief::new(&raw const (*node).base.base),
                                        ),
                                        c", from: ".as_ptr() as *const [i8; 9],
                                    ),
                                    current_range,
                                ),
                                c" to: ".as_ptr() as *const [i8; 6],
                            ),
                            &raw const new_range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn PrintRangesForBlock(this: *mut Self, id: i32) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(cout.p(), c"Block b".as_ptr()), id),
            c":".as_ptr(),
        );
        if *(*this).block_states_.op_index(id as usize) == node_ranges_block_state::kUninitialized {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c" ranges not initialized.\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
        let map = *(*this).ranges_.op_index(id as usize);
        {
            let mut begin_1 = rt::room!(HAMT_Iterator_<*mut ValueNode, Range>);
            HAMT::<*mut ValueNode, Range>::begin(&raw mut begin_1, map);
            let _begin_1 = rt::guard(&raw mut begin_1);
            let mut end_1 = rt::room!(HAMT_Iterator_<*mut ValueNode, Range>);
            HAMT::<*mut ValueNode, Range>::end(&raw mut end_1, map);
            let _end_1 = rt::guard(&raw mut end_1);
            while HAMT_Iterator_::<*mut ValueNode, Range>::op_ne(&raw const begin_1, &raw const end_1) {
                let mut parts = HAMT_Iterator_::<*mut ValueNode, Range>::op_deref(&raw const begin_1);
                let node = __Cr_get_T_610_8d36b::<*mut ValueNode, Range>(&raw mut parts);
                let range = __Cr_get_T_610_04e97::<*mut ValueNode, Range>(&raw mut parts);
                ostream::__Cr_op_shl_fn_54236(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_PrintNodeBrief_ref(
                                op_shl_char_traits_i8_i8_ptr(cout.p(), c"  ".as_ptr()),
                                &PrintNodeBrief::new(&raw const (**node).base.base),
                            ),
                            c": ".as_ptr(),
                        ),
                        range,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                HAMT_Iterator_::<*mut ValueNode, Range>::op_inc(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn Print(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Node ranges:\n".as_ptr());
        let range_1 = Graph::blocks((*this).graph_);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
        }
    }

    #[inline]
    pub unsafe fn IsInitialized(this: *const Self, block: *mut BasicBlock) -> bool {
        *(*this).block_states_.op_index(BasicBlock::id(block) as usize) != node_ranges_block_state::kUninitialized
    }

    #[inline]
    pub unsafe fn MarkBlockProcessed(this: *mut Self, block: *mut BasicBlock) {
        *(*this).block_states_.op_index(BasicBlock::id(block) as usize) = node_ranges_block_state::kProcessed;
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self, block: *mut BasicBlock, pred: *mut BasicBlock) {
        let map = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let pred_map = *(*this).ranges_.op_index(BasicBlock::id(pred) as usize);
        let mut union_ranges = NodeRanges_Join_Lambda { _empty: 0 };
        match *(*this).block_states_.op_index(BasicBlock::id(block) as usize) {
            node_ranges_block_state::kUninitialized => {
                *map = pred_map;
                *(*this).block_states_.op_index(BasicBlock::id(block) as usize) = node_ranges_block_state::kInitialized;
                if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                    if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                        {
                            rt::temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_u32_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 14>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 30>(
                                                t_1.live(),
                                                c"[ranges] Initializing Block b".as_ptr() as *const [i8; 30],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c" from Block b".as_ptr() as *const [i8; 14],
                                    ),
                                    BasicBlock::id(pred),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
                }
                return;
            }
            node_ranges_block_state::kInitialized => {
                // Absent keys mean GetStaticRange(), so drop non-shared keys.
                *map = HAMT::<*mut ValueNode, Range>::intersect_Lambda_ref_HAMT_ValueNode_ptr_Range_ref(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
            node_ranges_block_state::kProcessed => {
                // Inherited keys are already shared by all preds (which never lose
                // keys), so merge_into is equivalent and keeps `block`'s definitions.
                *map = HAMT::<*mut ValueNode, Range>::merge_into_Lambda_ref_HAMT_ValueNode_ptr_Range_ref(
                    map,
                    Self::zone(this),
                    pred_map,
                    &raw mut union_ranges,
                );
            }
            _ => {}
        }
        if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_u32_ref::<StdoutStream>(
                            op_shl_i8_array_ref::<StdoutStream, 14>(
                                op_shl_u32_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 25>(
                                        t_2.live(),
                                        c"[ranges] Merging Block b".as_ptr() as *const [i8; 25],
                                    ),
                                    BasicBlock::id(pred),
                                ),
                                c" into Block b".as_ptr() as *const [i8; 14],
                            ),
                            BasicBlock::id(block),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::PrintRangesForBlock(this, BasicBlock::id(block) as i32);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeRanges_Join_Lambda {
    pub _empty: u8,
}

impl NodeRanges_Join_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, r1: Range, r2: Range) -> Range { Range::Union(r1, r2) }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn NarrowUpdate(this: *mut Self, block: *mut BasicBlock, node: *mut ValueNode, narrowed_range: Range) {
        if IsConstantNode(NodeBase::opcode(&raw const (*node).base.base)) {
            // Don't narrow update constants.
            return;
        }
        let map = (*this).ranges_.op_index(BasicBlock::id(block) as usize);
        let current_range = HAMT::<*mut ValueNode, Range>::find_ValueNode_ptr_ref(map, &raw const node);
        if current_range.is_null() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 34>(
                                                t_1.live(),
                                                c"[ranges] Narrow update in Block b".as_ptr() as *const [i8; 34],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        c": ".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base),
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            &raw const narrowed_range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            *map = HAMT::<*mut ValueNode, Range>::insert_ValueNode_ptr(map, Self::zone(this), node, narrowed_range);
        } else if !narrowed_range.is_empty() {
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 7>(
                                op_shl_StdoutStream_Range_0(
                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                        op_shl_StdoutStream_PrintNodeBrief_0(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_u32_ref::<StdoutStream>(
                                                    op_shl_i8_array_ref::<StdoutStream, 34>(
                                                        t_2.live(),
                                                        c"[ranges] Narrow update in Block b".as_ptr()
                                                            as *const [i8; 34],
                                                    ),
                                                    BasicBlock::id(block),
                                                ),
                                                c": ".as_ptr() as *const [i8; 3],
                                            ),
                                            &PrintNodeBrief::new(&raw const (*node).base.base),
                                        ),
                                        c", from: ".as_ptr() as *const [i8; 9],
                                    ),
                                    current_range,
                                ),
                                c", to: ".as_ptr() as *const [i8; 7],
                            ),
                            &raw const narrowed_range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            *map = HAMT::<*mut ValueNode, Range>::insert_ValueNode_ptr(map, Self::zone(this), node, narrowed_range);
        } else if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::temp!(t_3, StdoutStream);
                StdoutStream::ctor(t_3.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_Range_0(
                        op_shl_i8_array_ref::<StdoutStream, 7>(
                            op_shl_StdoutStream_Range_0(
                                op_shl_i8_array_ref::<StdoutStream, 9>(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 44>(
                                                t_3.live(),
                                                c"[ranges] Failed narrowing update in Block b".as_ptr()
                                                    as *const [i8; 44],
                                            ),
                                            BasicBlock::id(block),
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base),
                                    ),
                                    c", from: ".as_ptr() as *const [i8; 9],
                                ),
                                current_range,
                            ),
                            c", to: ".as_ptr() as *const [i8; 7],
                        ),
                        &raw const narrowed_range,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn AddLessEqualConstraint(
        this: *mut Self,
        block: *mut BasicBlock,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) {
        ThreadedListBase_LessEqualConstraint_EmptyBase::Add_LessEqualConstraint_ptr(
            (*this).less_equals_.op_index(BasicBlock::id(block) as usize),
            Zone::internal_New_T_102_41a51::<LessEqualConstraint>(Self::zone(this), LessEqualConstraint::new(lhs, rhs)),
        );
    }

    #[inline]
    pub unsafe fn IsLessEqualConstraint(
        this: *mut Self,
        block: *mut BasicBlock,
        lhs: *mut ValueNode,
        rhs: *mut ValueNode,
    ) -> bool {
        if !Self::IsBlockTracked(this, block) {
            return false;
        }
        let range_1 = (*this).less_equals_.op_index(BasicBlock::id(block) as usize);
        let mut begin_1 = ThreadedListBase_LessEqualConstraint_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_LessEqualConstraint_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let constraint = *ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if LessEqualConstraint::is(constraint, lhs, rhs) {
                return true;
            }
            ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::base_op_inc_86725(&raw mut begin_1);
        }
        false
    }

    /// The graph optimizer that consumes these ranges can splice in new basic
    /// blocks (e.g. when expanding a node into a subgraph). Since range analysis
    /// does not run again over those blocks, they fall outside the analyzed id
    /// range and have no recorded ranges. Such untracked blocks are handled
    /// conservatively by returning the widest possible (static) range for their
    /// nodes.
    #[inline]
    pub unsafe fn IsBlockTracked(this: *const Self, block: *mut BasicBlock) -> bool {
        BasicBlock::id(block) < (*this).block_states_.size() as u32
    }
}

/// A block's RangeMap is first copied from a predecessor (kInitialized),
/// then also holds the block's own Phis and definitions (kProcessed).
pub type NodeRanges_BlockState = u8;
pub mod node_ranges_block_state {
    pub const kUninitialized: u8 = 0;
    pub const kInitialized: u8 = 1;
    pub const kProcessed: u8 = 2;
}

impl NodeRanges {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor {
    pub ranges_: *mut NodeRanges,
    pub current_block_: *mut BasicBlock,
    pub is_done_: bool,
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn new(node_ranges: *mut NodeRanges) -> Self {
        Self { ranges_: node_ranges, current_block_: std::ptr::null_mut::<BasicBlock>(), is_done_: false }
    }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) { (*this).is_done_ = true; }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        (*this).current_block_ = block;
        NodeRanges::MarkBlockProcessed((*this).ranges_, block);
        if BasicBlock::has_phi(block) {
            Self::ProcessPhis(this, block);
            if BasicBlock::is_loop(block) {
                // Resumable loop headers might not have a live forward predecessor:
                // that part of the code might be dead even though the loop is still
                // reachable via a resume point. Make sure we initialize phis in such
                // case. If the loop has a live predecessor, ProcessPhis is called
                // above, and this code is a no-op.
                Self::InitializeLoopPhisIfMissing(this, block);
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, mut block: *mut BasicBlock) -> BlockProcessResult {
        let control = NodeBase::TryCast::<JumpLoop, { NodeBase::opcode_of_JumpLoop }>(
            BasicBlock::control_node(block) as *mut NodeBase
        );
        if !control.is_null() {
            if !Self::ProcessLoopPhisBackedge(
                this,
                UnconditionalControlNode::target(&raw const (*control).base.base.base.base),
                block,
            ) {
                // We didn't reach a fixpoint for this loop, try this loop header
                // again.
                (*this).is_done_ = false;
            }
        } else {
            let unconditional =
                NodeBase::TryCast_UnconditionalControlNode(BasicBlock::control_node(block) as *mut NodeBase);
            if !unconditional.is_null() {
                let succ = UnconditionalControlNode::target(unconditional);
                // Resume edges into a resumable loop bypass its forward predecessor.
                if !(BasicBlock::is_loop(succ)
                    && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(succ)))
                {
                    NodeRanges::Join((*this).ranges_, succ, block);
                }
            } else {
                BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_17945(
                    block,
                    &mut RangeProcessor_PostProcessBasicBlock_Lambda { this_: this, block: &raw mut block },
                );
            }
        }
        block_process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeProcessor_PostProcessBasicBlock_Lambda {
    pub this_: *mut RangeProcessor,
    pub block: *mut *mut BasicBlock,
}

impl RangeProcessor_PostProcessBasicBlock_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        NodeRanges::Join((*(*this).this_).ranges_, succ, *(*this).block);
        // Because of split-edge, {succ} cannot have phis.
        RangeProcessor::ProcessNodeBase((*this).this_, BasicBlock::control_node(*(*this).block), succ);
    }
}

impl RangeProcessor {
    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag_ptr(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base,
            Range::Intersect(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Range::Smi(),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment_ptr(
        this: *mut Self,
        node: *mut Int32Increment,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Int32Add, p2: *const ProcessingState) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement_ptr(
        this: *mut Self,
        node: *mut Int32Decrement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Range::new(1),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract_ptr(
        this: *mut Self,
        node: *mut Int32Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add_ptr(
        this: *mut Self,
        node: *mut Float64Add,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Add(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Sub(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply_ptr(
        this: *mut Self,
        node: *mut Int32Multiply,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateTruncatingInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mul(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::Mod(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseAnd(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseOr(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::BitwiseXor(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::ShiftLeft(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base.base,
            Range::ShiftRight(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            &raw mut (*node).base.base.base.base,
            Range::ShiftRightLogical(
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)),
                Self::Get(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1)),
            ),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateInt32(
            this,
            &raw mut (*node).base.base.base.base,
            if BuiltinStringPrototypeCharCodeOrCodePointAt::mode(node)
                == BuiltinStringPrototypeCharCodeOrCodePointAt::kCharCodeAt
            {
                Range::new_isize(0, String_::kMaxUtf16CodeUnit as isize)
            } else {
                Range::new_isize(0, String_::kMaxCodePoint as isize)
            },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            node as *mut ValueNode,
            Self::UnsignedTypedArrayElementRange(LoadUnsignedIntTypedArrayElement::elements_kind(node)),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdateUint32(
            this,
            &raw mut (*node).base.base.base.base,
            Self::UnsignedTypedArrayElementRange(LoadUnsignedIntConstantTypedArrayElement::elements_kind(node)),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField_ptr(
        this: *mut Self,
        node: *mut LoadTaggedField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if LoadTaggedField::type_(node) == node_type::kSmi {
            Self::UnionUpdate(
                this,
                node as *mut ValueNode,
                if LoadTaggedField::is_array_length(node) == is_array_length::kYes {
                    Range::NonNegativeSmi()
                } else {
                    Range::Smi()
                },
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if LoadFixedArrayElement::load_type(node) == load_type::kSmi {
            Self::UnionUpdate(this, &raw mut (*node).base.base.base.base, Range::Smi());
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_443_560a7<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_443_7c539<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::UnionUpdate(this, node as *mut ValueNode, Range::Int32());
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_443_c871b<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let info = NodeBase::exception_handler_info(node as *mut NodeBase);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler =
                ExceptionHandlerInfo::catch_block(NodeBase::exception_handler_info(node as *mut NodeBase));
            NodeRanges::Join((*this).ranges_, exception_handler, (*this).current_block_);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessControlNodeFor(this: *mut Self, node: *mut BranchIfInt32Compare, succ: *mut BasicBlock) {
        let lhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let rhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1);
        let lhs_range = Self::Get(this, lhs);
        let rhs_range = Self::Get(this, rhs);
        match BranchIfInt32Compare::operation(node) {
            operation::kLessThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThan(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThanOrEqual(rhs_range, lhs_range),
                    );
                }
            }
            operation::kLessThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThanOrEqual(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThan(rhs_range, lhs_range),
                    );
                }
            }
            operation::kGreaterThan => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThan(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThanOrEqual(rhs_range, lhs_range),
                    );
                }
            }
            operation::kGreaterThanOrEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainGreaterThanOrEqual(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainLessThanOrEqual(rhs_range, lhs_range),
                    );
                } else {
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        lhs,
                        Range::ConstrainLessThan(lhs_range, rhs_range),
                    );
                    NodeRanges::NarrowUpdate(
                        (*this).ranges_,
                        succ,
                        rhs,
                        Range::ConstrainGreaterThan(rhs_range, lhs_range),
                    );
                }
            }
            operation::kEqual | operation::kStrictEqual => {
                if BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ {
                    let eq = Range::Intersect(lhs_range, rhs_range);
                    NodeRanges::NarrowUpdate((*this).ranges_, succ, lhs, eq);
                    NodeRanges::NarrowUpdate((*this).ranges_, succ, rhs, eq);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        if BranchIfInt32Compare::operation(node) == operation::kLessThan
            && BranchControlNode::if_true(&raw const (*node).base.base.base.base) == succ
        {
            NodeRanges::AddLessEqualConstraint((*this).ranges_, succ, lhs, rhs);
        }
    }

    #[inline]
    pub unsafe fn ProcessNodeBase(this: *mut Self, node: *mut ControlNode, succ: *mut BasicBlock) {
        match NodeBase::opcode(node as *const NodeBase) {
            opcode::kAbort => {}
            opcode::kReturn => {}
            opcode::kDeopt => {}
            opcode::kThrow => {}
            opcode::kSwitch => {}
            opcode::kBranchIfSmi => {}
            opcode::kBranchIfRootConstant => {}
            opcode::kBranchIfToBooleanTrue => {}
            opcode::kBranchIfInt32ToBooleanTrue => {}
            opcode::kBranchIfInt32BitwiseAndNonZero => {}
            opcode::kBranchIfIntPtrToBooleanTrue => {}
            opcode::kBranchIfFloat64ToBooleanTrue => {}
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => {}
            opcode::kBranchIfFloat64IsHole => {}
            opcode::kBranchIfFloat64IsUndefinedOrHole => {}
            opcode::kBranchIfReferenceEqual => {}
            opcode::kBranchIfInt32Compare => {
                Self::ProcessControlNodeFor(this, NodeBase::Cast::<BranchIfInt32Compare>(node as *mut NodeBase), succ);
            }
            opcode::kBranchIfUint32Compare => {}
            opcode::kBranchIfFloat64Compare => {}
            opcode::kBranchIfUndefinedOrNull => {}
            opcode::kBranchIfUndetectable => {}
            opcode::kBranchIfJSReceiver => {}
            opcode::kBranchIfTypedArrayBounds => {}
            opcode::kJump => {}
            opcode::kCheckpointedJump => {}
            opcode::kJumpLoop => {}
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn is_done(this: *const Self) -> bool { (*this).is_done_ }

    #[inline]
    pub unsafe fn Get(this: *mut Self, node: *mut ValueNode) -> Range {
        NodeRanges::Get((*this).ranges_, (*this).current_block_, node)
    }

    #[inline]
    pub unsafe fn UnionUpdate(this: *mut Self, node: *mut ValueNode, range: Range) {
        NodeRanges::UnionUpdate((*this).ranges_, (*this).current_block_, node, range);
    }

    #[inline]
    pub unsafe fn UnionUpdateInt32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        NodeRanges::UnionUpdate((*this).ranges_, (*this).current_block_, node, Range::Intersect(Range::Int32(), range));
    }

    #[inline]
    pub unsafe fn UnionUpdateTruncatingInt32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // Nodes with Int32 value representation without overflow check will
        // truncate their values back to Int32. If they overflow, their ranges are
        // approximated to Range::Int32().
        NodeRanges::UnionUpdate(
            (*this).ranges_,
            (*this).current_block_,
            node,
            if range.IsInt32() { range } else { Range::Int32() },
        );
    }

    #[inline]
    pub unsafe fn UnsignedTypedArrayElementRange(kind: ElementsKind) -> Range {
        match kind {
            UINT8_ELEMENTS | UINT8_CLAMPED_ELEMENTS => Range::new_isize(0, kMaxUInt8 as isize),
            UINT16_ELEMENTS => Range::new_isize(0, kMaxUInt16 as isize),
            _ => Range::Uint32(),
        }
    }

    #[inline]
    pub unsafe fn UnionUpdateUint32(this: *mut Self, node: *mut ValueNode, range: Range) {
        // WARNING: This entails that the current range analysis cannot be used to
        // identify truncation, since we always intersect Int32 operations range.
        NodeRanges::UnionUpdate(
            (*this).ranges_,
            (*this).current_block_,
            node,
            Range::Intersect(Range::Uint32(), range),
        );
    }

    #[inline]
    pub unsafe fn ProcessPhis(this: *mut Self, block: *mut BasicBlock) {
        let pred_count: i32 = if BasicBlock::is_loop(block) {
            BasicBlock::predecessor_count(block).wrapping_sub(1)
        } else {
            BasicBlock::predecessor_count(block)
        };
        let range_1 = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            // Union all inputs first, so the phi is inserted only once.
            let mut phi_range = __Cr_optional_15d95::<Range>::__Cr_new_0c043();
            for i in 0..pred_count {
                let pred = BasicBlock::predecessor_at(block, i);
                if !NodeRanges::IsInitialized((*this).ranges_, pred) {
                    // Live forward preds are processed before `block`.
                    continue;
                }
                let mut input_range =
                    NodeRanges::Get((*this).ranges_, pred, NodeBase::input_node(&raw mut (*phi).base.base, i));
                if ValueNode::is_int32(phi as *const ValueNode) {
                    // Since phi representation selector promoted this phi to Int32,
                    // take its range into consideration.
                    input_range = Range::Intersect(Range::Int32(), input_range);
                }
                __Cr_optional_15d95::<Range>::__Cr_op_assign_T_444_c0b3f(
                    &raw mut phi_range,
                    if __Cr_optional_15d95::<Range>::__Cr_to_bool_const_7821f(&raw const phi_range) {
                        Range::Union(
                            *__Cr_optional_15d95::<Range>::__Cr_op_deref_c7901(&raw mut phi_range),
                            input_range,
                        )
                    } else {
                        input_range
                    },
                );
            }
            if __Cr_optional_15d95::<Range>::__Cr_to_bool_const_7821f(&raw const phi_range) {
                NodeRanges::UnionUpdate(
                    (*this).ranges_,
                    block,
                    phi as *mut ValueNode,
                    *__Cr_optional_15d95::<Range>::__Cr_op_deref_c7901(&raw mut phi_range),
                );
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn InitializeLoopPhisIfMissing(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_phi(block) {
            return;
        }
        let range_1 = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            NodeRanges::InitializeRangeIfMissing(
                (*this).ranges_,
                block,
                phi as *mut ValueNode,
                if ValueNode::is_int32(phi as *const ValueNode) { Range::Int32() } else { Range::All() },
            );
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
        }
    }

    /// Returns true if the loop reach a fixpoint.
    #[inline]
    pub unsafe fn ProcessLoopPhisBackedge(
        this: *mut Self,
        block: *mut BasicBlock,
        backedge_pred: *mut BasicBlock,
    ) -> bool {
        if !BasicBlock::has_phi(block) {
            return true;
        }
        if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_u32_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 47>(
                            t_1.live(),
                            c"[ranges] >>>> Processing backedges for Block b".as_ptr() as *const [i8; 47],
                        ),
                        BasicBlock::id(block),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        let mut is_done = true;
        let range_1 = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            let range = NodeRanges::Get((*this).ranges_, block, phi as *mut ValueNode);
            let backedge = NodeRanges::Get((*this).ranges_, backedge_pred, Phi::backedge(phi));
            let mut widened = Range::Widen(range, backedge);
            if ValueNode::is_int32(phi as *const ValueNode) {
                // Since phi representation selector promoted this phi to Int32,
                // take its range into consideration when widening.
                widened = Range::Intersect(Range::Int32(), widened);
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                op_shl_i8_array_ref::<StdoutStream, 21>(
                                    t_2.live(),
                                    c"[ranges] Processing ".as_ptr() as *const [i8; 21],
                                ),
                                &PrintNodeBrief::new(&raw const (*phi).base.base),
                            ),
                            c":".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 23>(
                                t_3.live(),
                                c"[ranges]     before = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const range,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 23>(
                                t_4.live(),
                                c"[ranges]     new    = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const backedge,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_Range_0(
                            op_shl_i8_array_ref::<StdoutStream, 23>(
                                t_5.live(),
                                c"[ranges]     widen  = ".as_ptr() as *const [i8; 23],
                            ),
                            &raw const widened,
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            if !range.op_eq(widened) {
                if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                    {
                        rt::temp!(t_6, StdoutStream);
                        StdoutStream::ctor(t_6.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 30>(
                                t_6.live(),
                                c"[ranges] FIXPOINT NOT REACHED".as_ptr() as *const [i8; 30],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                is_done = false;
                NodeRanges::UnionUpdate((*this).ranges_, block, phi as *mut ValueNode, widened);
            }
            if (*v8_flags.p()).trace_maglev_range_analysis.to_bool() {
                {
                    rt::temp!(t_7, StdoutStream);
                    StdoutStream::ctor(t_7.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_u32_ref::<StdoutStream>(
                            op_shl_i8_array_ref::<StdoutStream, 54>(
                                t_7.live(),
                                c"[ranges] <<<< End of processing backedges for Block b".as_ptr() as *const [i8; 54],
                            ),
                            BasicBlock::id(block),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
        }
        is_done
    }
}

impl NodeRanges {
    #[inline]
    pub unsafe fn ProcessGraph(this: *mut Self) {
        // TODO(victorgomes): The first pass could be shared with another
        // optimization.
        let mut processor = GraphProcessor::<RangeProcessor>::new_NodeRanges_ref(this);
        while !RangeProcessor::is_done(GraphProcessor::<RangeProcessor>::node_processor(&raw mut processor)) {
            GraphProcessor::<RangeProcessor>::maglev_ProcessGraph_Graph_ptr_ff7b0(&raw mut processor, (*this).graph_);
        }
    }
}
