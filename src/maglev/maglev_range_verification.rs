// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-verification.cc, src/maglev/maglev-range-verification.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::check;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_printer::Process;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{AssertRangeFloat64, AssertRangeInt32, NodeBase, ValueNode, is_constant_node};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducerMaglevRangeVerificationProcessor};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevRangeVerificationProcessor {
    pub reducer: MaglevReducerMaglevRangeVerificationProcessor,
    pub ranges: *mut NodeRanges,
}

impl MaglevRangeVerificationProcessor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MaglevReducerMaglevRangeVerificationProcessor::destroy(&raw mut (*this).reducer);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MaglevRangeVerificationProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MaglevRangeVerificationProcessor::destroy(this) }
}

impl MaglevRangeVerificationProcessor {
    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }
}

impl Process<NodeBase> for MaglevRangeVerificationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        MaglevRangeVerificationProcessor::process(this, node, state)
    }
}

impl MaglevRangeVerificationProcessor {
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) {
        MaglevReducerMaglevRangeVerificationProcessor::construct(
            &raw mut (*this).reducer,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).ranges = ranges;
    }

    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerMaglevRangeVerificationProcessor::set_current_block(&raw mut (*this).reducer, block);
        BlockProcessResult::Continue
    }

    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerMaglevRangeVerificationProcessor::flush_nodes_to_block(&raw mut (*this).reducer);
        BlockProcessResult::Continue
    }

    pub unsafe fn process_value_node(
        this: *mut Self,
        node: *mut ValueNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if is_constant_node(NodeBase::opcode(&raw const (*node).base.base)) {
            return ProcessResult::Continue;
        }
        if ValueNode::use_count(node) == 0
            && !NodeBase::properties(&raw const (*node).base.base).is_required_when_unused()
        {
            return ProcessResult::Continue;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*node).base.base) {
            MaglevReducerMaglevRangeVerificationProcessor::set_new_node_position(
                &raw mut (*this).reducer,
                BasicBlockPosition::start(),
            );
        } else {
            // Add nodes after the visiting one.
            MaglevReducerMaglevRangeVerificationProcessor::set_new_node_position(
                &raw mut (*this).reducer,
                BasicBlockPosition::at(ProcessingState::node_index(state).wrapping_add(1)),
            );
        }
        // TODO(victorgomes): If the range is empty, the node should be unused, can we
        // verify something about that?
        let mut range = NodeRanges::get(
            (*this).ranges,
            MaglevReducerMaglevRangeVerificationProcessor::current_block(&raw const (*this).reducer),
            node,
        );
        if range.is_all() || range.is_empty() {
            return ProcessResult::Continue;
        }
        if ValueNode::is_int32(node) {
            check!(range.is_int32(), c"range.IsInt32()");
            MaglevReducerMaglevRangeVerificationProcessor::add_new_node_no_input_conversion_range::<
                AssertRangeInt32,
                { NodeBase::OPCODE_OF_ASSERT_RANGE_INT32 as u16 },
            >(
                &raw mut (*this).reducer,
                initializer_list::<*mut ValueNode> {
                    __begin: &[node] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size: 1,
                },
                &raw mut range,
            );
        }
        if ValueNode::is_float64(node) {
            MaglevReducerMaglevRangeVerificationProcessor::add_new_node_no_input_conversion_range::<
                AssertRangeFloat64,
                { NodeBase::OPCODE_OF_ASSERT_RANGE_FLOAT64 as u16 },
            >(
                &raw mut (*this).reducer,
                initializer_list::<*mut ValueNode> {
                    __begin: &[node] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size: 1,
                },
                &raw mut range,
            );
        }
        // TODO(victorgomes): Add a range verification when a range is narrowed after
        // branches.

        ProcessResult::Continue
    }
}

impl Process<ValueNode> for MaglevRangeVerificationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ValueNode, state: *const ProcessingState) -> ProcessResult {
        MaglevRangeVerificationProcessor::process_value_node(this, node, state)
    }
}
