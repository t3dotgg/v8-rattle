// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-verification.cc, src/maglev/maglev-range-verification.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::check;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{AssertRangeFloat64, AssertRangeInt32, NodeBase, ValueNode, is_constant_node};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducerMaglevRangeVerificationProcessor};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevRangeVerificationProcessor {
    pub reducer: MaglevReducerMaglevRangeVerificationProcessor,
    pub ranges: Ptr<NodeRanges>,
}

impl MaglevRangeVerificationProcessor {
    #[inline]
    pub unsafe fn destroy(&self) { self.reducer.destroy(); }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn construct(&self, graph: Ptr<Graph>, ranges: Ptr<NodeRanges>) {
        self.reducer.construct(self.p(), graph, Ptr::null());
        self.m().ranges = ranges;
    }

    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.reducer.set_current_block(block);
        BlockProcessResult::Continue
    }

    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.reducer.flush_nodes_to_block();
        BlockProcessResult::Continue
    }

    pub unsafe fn process_value_node(&self, node: Ptr<ValueNode>, state: Ptr<ProcessingState>) -> ProcessResult {
        if is_constant_node(node.opcode()) {
            return ProcessResult::Continue;
        }
        if node.use_count() == 0 && !node.properties().is_required_when_unused() {
            return ProcessResult::Continue;
        }
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
            self.reducer.set_new_node_position(BasicBlockPosition::start());
        } else {
            // Add nodes after the visiting one.
            self.reducer.set_new_node_position(BasicBlockPosition::at(state.node_index().wrapping_add(1)));
        }
        // TODO(victorgomes): If the range is empty, the node should be unused, can we
        // verify something about that?
        let mut range = self.ranges.get(self.reducer.current_block(), node);
        if range.is_all() || range.is_empty() {
            return ProcessResult::Continue;
        }
        if node.is_int32() {
            check!(range.is_int32(), c"range.IsInt32()");
            self.reducer.add_new_node_no_input_conversion_3::<AssertRangeInt32, _, 0, { NodeBase::OPCODE_OF_ASSERT_RANGE_INT32 as u16 }, NodeBase>(initializer_list::of(&[node]), range.p());
        }
        if node.is_float64() {
            self.reducer.add_new_node_no_input_conversion_3::<AssertRangeFloat64, _, 0, { NodeBase::OPCODE_OF_ASSERT_RANGE_FLOAT64 as u16 }, NodeBase>(initializer_list::of(&[node]), range.p());
        }
        // TODO(victorgomes): Add a range verification when a range is narrowed after
        // branches.

        ProcessResult::Continue
    }
}
