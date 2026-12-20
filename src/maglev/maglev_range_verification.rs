// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-range-verification.cc, src/maglev/maglev-range-verification.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::V8_Fatal;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_ir::{IsConstantNode, NodeBase, ValueNode};
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_MaglevRangeVerificationProcessor};

impl MaglevRangeVerificationProcessor {
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, ranges: *mut NodeRanges) {
        MaglevReducer_MaglevRangeVerificationProcessor::ctor(
            &raw mut (*this).reducer_,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).ranges_ = ranges;
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_MaglevRangeVerificationProcessor::set_current_block(&raw mut (*this).reducer_, block);
        block_process_result::kContinue
    }

    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_MaglevRangeVerificationProcessor::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    pub unsafe fn Process_ValueNode_ptr(
        this: *mut Self,
        node: *mut ValueNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if IsConstantNode(NodeBase::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        if ValueNode::use_count(node) == 0
            && !NodeBase::properties(&raw const (*node).base.base).is_required_when_unused()
        {
            return process_result::kContinue;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(&raw const (*node).base.base) {
            MaglevReducer_MaglevRangeVerificationProcessor::SetNewNodePosition(
                &raw mut (*this).reducer_,
                BasicBlockPosition::Start(),
            );
        } else {
            // Add nodes after the visiting one.
            MaglevReducer_MaglevRangeVerificationProcessor::SetNewNodePosition(
                &raw mut (*this).reducer_,
                BasicBlockPosition::At(ProcessingState::node_index(state).wrapping_add(1)),
            );
        }
        // TODO(victorgomes): If the range is empty, the node should be unused, can we
        // verify something about that?
        let mut range = NodeRanges::Get(
            (*this).ranges_,
            MaglevReducer_MaglevRangeVerificationProcessor::current_block(&raw const (*this).reducer_),
            node,
        );
        if range.is_all() || range.is_empty() {
            return process_result::kContinue;
        }
        if ValueNode::is_int32(node) {
            rt::check!(range.IsInt32(), V8_Fatal, c"range.IsInt32()");
            MaglevReducer_MaglevRangeVerificationProcessor::AddNewNodeNoInputConversion_AssertRangeInt32_Range_ref(
                &raw mut (*this).reducer_,
                initializer_list::<*mut ValueNode> {
                    __begin_: &[node] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size_: 1,
                },
                &raw mut range,
            );
        }
        if ValueNode::is_float64(node) {
            MaglevReducer_MaglevRangeVerificationProcessor::AddNewNodeNoInputConversion_AssertRangeFloat64_Range_ref(
                &raw mut (*this).reducer_,
                initializer_list::<*mut ValueNode> {
                    __begin_: &[node] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size_: 1,
                },
                &raw mut range,
            );
        }
        // TODO(victorgomes): Add a range verification when a range is narrowed after
        // branches.

        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevRangeVerificationProcessor {
    pub reducer_: MaglevReducer_MaglevRangeVerificationProcessor,
    pub ranges_: *mut NodeRanges,
}

impl MaglevRangeVerificationProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevReducer_MaglevRangeVerificationProcessor::dtor(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }
}
