// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-phase.cc, src/compiler/turboshaft/instruction-selection-phase.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::ios::ios_base;
use crate::lib::string_view::basic_string_view;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::base::vector::base_VectorOf_T_256_de741;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::backend::instruction::{InstructionSequence, op_shl_InstructionSequence_ref};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::turbofan_graph_visualizer::{
    InstructionSequenceAsJSON, TurboJsonFile, op_shl_InstructionSequenceAsJSON_ref,
};
use crate::src::compiler::turboshaft::graph::{
    Block, Graph, Graph_OperationIterator, PredecessorIterator, block_custom_data_kind,
};
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, IsUnlikelySuccessor, Operation, OperationT, SuccessorBlocks_Block_ref,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::diagnostics::code_tracer::{CodeTracer, CodeTracer_StreamScope};
use crate::src::flags::flags::v8_flags;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_pair_const_Block_ptr_usize};

pub unsafe fn TraceSequence(
    info: *mut OptimizedCompilationInfo,
    sequence: *mut InstructionSequence,
    broker: *mut JSHeapBroker,
    code_tracer: *mut CodeTracer,
    phase_name: *const i8,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, broker, true);
        let _scope = rt::guard(scope);
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::app);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_InstructionSequenceAsJSON_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                json_of as *mut ostream,
                                                c"{\"name\":\"".as_ptr(),
                                            ),
                                            phase_name,
                                        ),
                                        c"\",\"type\":\"sequence\"".as_ptr(),
                                    ),
                                    c",\"blocks\":".as_ptr(),
                                ),
                                &InstructionSequenceAsJSON { sequence_: sequence },
                            ),
                            c",\"register_allocation\":{".as_ptr(),
                        ),
                        c"\"fixed_double_live_ranges\": {}".as_ptr(),
                    ),
                    c",\"fixed_live_ranges\": {}".as_ptr(),
                ),
                c",\"live_ranges\": {}".as_ptr(),
            ),
            c"}},\n".as_ptr(),
        );
    }
    if OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, broker, true);
        let _scope_2 = rt::guard(scope);
        rt::local!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        op_shl_InstructionSequence_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        CodeTracer_StreamScope::stream(tracing_scope),
                        c"----- Instruction sequence ".as_ptr(),
                    ),
                    phase_name,
                ),
                c" -----\n".as_ptr(),
            ),
            sequence,
        );
    }
}

impl TurboshaftSpecialRPONumberer {
    pub unsafe fn ComputeSpecialRPO(ret: *mut ZoneVector<u32>, this: *mut Self) {
        let mut stack = ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::new(Self::zone(this));
        let _stack = rt::guard(&raw mut stack);
        let mut backedges = ZoneVector_pair_const_Block_ptr_usize::new(Self::zone(this));
        // Determined empirically on a large Wasm module. Since they are allocated
        // only once per function compilation, the memory usage is not critical.
        ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::internal_reserve_usize_e909e(
            &raw mut stack,
            64,
        );
        ZoneVector_pair_const_Block_ptr_usize::internal_reserve_usize_6018d(&raw mut backedges, 32);
        let mut num_loops: usize = 0;
        let Push = TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda { this_: this, stack: &raw mut stack };
        let entry = Graph::StartBlock_const((*this).graph_);
        // Find correct insertion point within existing order.
        let mut order: *const Block = std::ptr::null::<Block>();
        TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda::call(
            &raw const Push,
            Graph::StartBlock_const((*this).graph_),
        );
        while !ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::empty(&raw const stack) {
            let frame = ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::back(&raw mut stack);
            if (*frame).index < <base_SmallVector_fb147<*mut Block, 4>>::size(&raw const (*frame).successors) {
                // Process the next successor.
                let v_1 = (*frame).index;
                (*frame).index = v_1.wrapping_add(1);
                let mut succ = *<base_SmallVector_fb147<*mut Block, 4>>::op_index(&raw mut (*frame).successors, v_1)
                    as *const Block;
                if Self::rpo_number(this, succ) == Self::kBlockVisited1 {
                    continue;
                }
                if Self::rpo_number(this, succ) == Self::kBlockOnStack {
                    // The successor is on the stack, so this is a backedge (cycle).
                    ZoneVector_pair_const_Block_ptr_usize::emplace_back_T(
                        &raw mut backedges,
                        &raw mut (*frame).block,
                        &mut (*frame).index.wrapping_sub(1),
                    );
                    // Assign a new loop number to the header.
                    Self::set_loop_number(this, succ, num_loops);
                    num_loops = num_loops.wrapping_add(1);
                } else {
                    // Push the successor onto the stack.
                    TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda::call(&raw const Push, succ);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = Self::PushFront(this, order, (*frame).block);
                Self::set_rpo_number(this, (*frame).block, Self::kBlockVisited1);
                ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::internal_pop_back_aa185(
                    &raw mut stack,
                );
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops == 0 {
            Self::ComputeBlockPermutation(ret, this, entry);
            return;
        }
        // Otherwise, compute the loop information from the backedges in order
        // to perform a traversal that groups loop bodies together.
        Self::ComputeLoopInfo(this, num_loops, &raw mut backedges);
        // Initialize the "loop stack". We assume that the entry cannot be a loop
        // header.
        rt::check!(!Self::has_loop_number(this, entry), V8_Fatal, c"!has_loop_number(entry)");
        let mut loop_: *mut TurboshaftSpecialRPONumberer_LoopInfo =
            std::ptr::null_mut::<TurboshaftSpecialRPONumberer_LoopInfo>();
        order = std::ptr::null::<Block>();
        // Perform an iterative post-order traversal, visiting loop bodies before
        // edges that lead out of loops. Visits each block once, but linking loop
        // sections together is linear in the loop size, so overall is
        // O(|B| + max(loop_depth) * max(|loop|))
        TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda::call(
            &raw const Push,
            Graph::StartBlock_const((*this).graph_),
        );
        while !ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::empty(&raw const stack) {
            let frame = ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::back(&raw mut stack);
            let block = (*frame).block;
            let mut succ: *const Block = std::ptr::null::<Block>();
            if (*frame).index < <base_SmallVector_fb147<*mut Block, 4>>::size(&raw const (*frame).successors) {
                // Process the next normal successor.
                let v_2 = (*frame).index;
                (*frame).index = v_2.wrapping_add(1);
                succ = *<base_SmallVector_fb147<*mut Block, 4>>::op_index(&raw mut (*frame).successors, v_2);
            } else if Self::has_loop_number(this, block) {
                // Process additional outgoing edges from the loop header.
                if Self::rpo_number(this, block) == Self::kBlockOnStack {
                    // Finish the loop body the first time the header is left on the
                    // stack.
                    (*loop_).start = Self::PushFront(this, order, block);
                    order = (*loop_).end;
                    Self::set_rpo_number(this, block, Self::kBlockVisited2);
                    // Pop the loop stack and continue visiting outgoing edges within
                    // the context of the outer loop, if any.
                    loop_ = (*loop_).prev;
                    // We leave the loop header on the stack; the rest of this iteration
                    // and later iterations will go through its outgoing edges list.
                }
                // Use the next outgoing edge if there are any.
                let outgoing_index = (*frame)
                    .index
                    .wrapping_sub(<base_SmallVector_fb147<*mut Block, 4>>::size(&raw const (*frame).successors));
                let info = ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(
                    &raw mut (*this).loops_,
                    Self::loop_number(this, block),
                );
                if block != entry
                    && outgoing_index < <base_SmallVector_fb147<*const Block, 4>>::size(&raw const (*info).outgoing)
                {
                    succ =
                        *<base_SmallVector_fb147<*const Block, 4>>::op_index(&raw mut (*info).outgoing, outgoing_index);
                    (*frame).index = (*frame).index.wrapping_add(1);
                }
            }
            if !succ.is_null() {
                // Process the next successor.
                if Self::rpo_number(this, succ) == Self::kBlockOnStack {
                    continue;
                }
                if Self::rpo_number(this, succ) == Self::kBlockVisited2 {
                    continue;
                }
                if !loop_.is_null() && !SparseBitVector::Contains((*loop_).members, Block::index(succ).id() as i32) {
                    // The successor is not in the current loop or any nested loop.
                    // Add it to the outgoing edges of this loop and visit it later.
                    TurboshaftSpecialRPONumberer_LoopInfo::AddOutgoing(loop_, Self::zone(this), succ);
                } else {
                    // Push the successor onto the stack.
                    TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda::call(&raw const Push, succ);
                    if Self::has_loop_number(this, succ) {
                        // Push the inner loop onto the loop stack.
                        let next = ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(
                            &raw mut (*this).loops_,
                            Self::loop_number(this, succ),
                        );
                        (*next).end = order;
                        (*next).prev = loop_;
                        loop_ = next;
                    }
                }
            } else {
                // Finish with all successors of the current block.
                if Self::has_loop_number(this, block) {
                    // If we are going to pop a loop header, then add its entire body.
                    let info = ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(
                        &raw mut (*this).loops_,
                        Self::loop_number(this, block),
                    );
                    let mut b = (*info).start;
                    loop {
                        if (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(
                            &raw mut (*this).block_data_.base,
                            Block::index(b),
                        ))
                        .rpo_next
                            == (*info).end
                        {
                            Self::PushFront(this, order, b);
                            (*info).end = order;
                            break;
                        }
                        b = (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(&raw mut (*this).block_data_.base, Block::index(b))).rpo_next;
                    }
                    order = (*info).start;
                } else {
                    // Pop a single node off the stack and add it to the order.
                    order = Self::PushFront(this, order, block);
                    Self::set_rpo_number(this, block, Self::kBlockVisited2);
                }
                ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::internal_pop_back_aa185(
                    &raw mut stack,
                );
            }
        }
        Self::ComputeBlockPermutation(ret, this, entry);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda {
    pub this_: *mut TurboshaftSpecialRPONumberer,
    pub stack: *mut ZoneVector<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>,
}

impl TurboshaftSpecialRPONumberer_ComputeSpecialRPO_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut block: *const Block) {
        rt::local!(succs, base_SmallVector_fb147<*mut Block, 4>);
        SuccessorBlocks_Block_ref(succs, block, (*(*this).this_).graph_);
        let _succs = rt::guard(succs);
        ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::emplace_back_Block_ptr_ref_41c2(
            (*this).stack,
            &raw mut block,
            &mut 0,
            succs,
        );
        TurboshaftSpecialRPONumberer::set_rpo_number((*this).this_, block, TurboshaftSpecialRPONumberer::kBlockOnStack);
    }
}

impl TurboshaftSpecialRPONumberer {
    /// Computes loop membership from the backedges of the control flow graph.
    pub unsafe fn ComputeLoopInfo(
        this: *mut Self,
        num_loops: usize,
        backedges: *mut ZoneVector_pair_const_Block_ptr_usize,
    ) {
        let mut stack = ZoneVector::<*const Block>::new(Self::zone(this));
        // Extend loop information vector.
        {
            rt::temp!(t_1, TurboshaftSpecialRPONumberer_LoopInfo);
            let v_2 = t_1.p();
            (*v_2).header = std::ptr::null::<Block>();
            (*v_2).outgoing = rt::zeroed!(base_SmallVector_fb147<*const Block, 4>);
            <base_SmallVector_fb147<*const Block, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*v_2).outgoing);
            (*v_2).members = std::ptr::null_mut::<SparseBitVector>();
            (*v_2).prev = std::ptr::null_mut::<TurboshaftSpecialRPONumberer_LoopInfo>();
            (*v_2).end = std::ptr::null::<Block>();
            (*v_2).start = std::ptr::null::<Block>();
            ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::resize_LoopInfo_ref(
                &raw mut (*this).loops_,
                num_loops,
                t_1.live(),
            );
        }
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * |loop|)
        for at_1 in rt::each(
            ZoneVector_pair_const_Block_ptr_usize::begin(backedges),
            ZoneVector_pair_const_Block_ptr_usize::end(backedges),
        ) {
            let pair { first: backedge, second: header_index } = *at_1;
            let header: *const Block = {
                rt::temp!(t_4, base_SmallVector_fb147<*mut Block, 4>);
                SuccessorBlocks_Block_ref(t_4.p(), backedge, (*this).graph_);
                *<base_SmallVector_fb147<*mut Block, 4>>::op_index(t_4.live(), header_index)
            };
            let loop_num = Self::loop_number(this, header);
            (*ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                .header = header;
            (*ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                .members = Zone::internal_New_T_102_41a51::<SparseBitVector>(
                Self::zone(this),
                SparseBitVector::new(Self::zone(this)),
            );
            if backedge != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                SparseBitVector::Add(
                    (*ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(&raw mut (*this).loops_, loop_num))
                        .members,
                    Block::index(backedge).id() as i32,
                );
                ZoneVector::<*const Block>::internal_push_back_T_8c5cf(&raw mut stack, &raw const backedge);
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while !ZoneVector::<*const Block>::empty(&raw const stack) {
                let block = *ZoneVector::<*const Block>::back(&raw mut stack);
                ZoneVector::<*const Block>::internal_pop_back_25ff7(&raw mut stack);
                let range_2 = Block::PredecessorsIterable(block);
                let mut begin_2 = range_2.begin();
                let end_2 = range_2.end();
                while begin_2.op_ne(end_2) {
                    let pred = begin_2.op_deref();
                    if pred != header {
                        if !SparseBitVector::Contains(
                            (*ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(
                                &raw mut (*this).loops_,
                                loop_num,
                            ))
                            .members,
                            Block::index(pred).id() as i32,
                        ) {
                            SparseBitVector::Add(
                                (*ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::op_index(
                                    &raw mut (*this).loops_,
                                    loop_num,
                                ))
                                .members,
                                Block::index(pred).id() as i32,
                            );
                            ZoneVector::<*const Block>::internal_push_back_T_8c5cf(&raw mut stack, &raw const pred);
                        }
                    }
                    PredecessorIterator::op_inc(&raw mut begin_2);
                }
            }
        }
    }

    pub unsafe fn ComputeBlockPermutation(ret: *mut ZoneVector<u32>, this: *mut Self, entry: *const Block) {
        *ret = ZoneVector::<u32>::internal_new_usize_Zone_ptr_bf0ce(
            Graph::block_count((*this).graph_) as usize,
            Self::zone(this),
        );
        let mut i: usize = 0;
        let mut b = entry;
        while !b.is_null() {
            let v_1 = i;
            i = v_1.wrapping_add(1);
            *ZoneVector::<u32>::op_index(ret, v_1) = Block::index(b).id();
            b = (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(
                &raw mut (*this).block_data_.base,
                Block::index(b),
            ))
            .rpo_next;
        }
    }
}

pub unsafe fn PropagateDeferred(graph: *mut Graph) {
    Block::set_custom_data(Graph::StartBlock(graph), 0, block_custom_data_kind::kDeferredInSchedule);
    let range_1 = Graph::blocks(graph);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while !begin_1.op_eq(end_1) {
        let block = begin_1.op_deref();
        let mut predecessor = Block::LastPredecessor(block) as *const Block;
        if !predecessor.is_null() {
            if Block::IsLoop(block) {
                // We only consider the forward edge for loop headers.
                predecessor = Block::NeighboringPredecessor(predecessor);
                Block::set_custom_data(
                    block,
                    Block::get_custom_data(predecessor, block_custom_data_kind::kDeferredInSchedule),
                    block_custom_data_kind::kDeferredInSchedule,
                );
            } else if Block::NeighboringPredecessor(predecessor).is_null() {
                // This block has only a single predecessor. Due to edge-split form, those
                // are the only blocks that can be the target of a branch-like op which
                // might potentially provide a BranchHint to defer this block.
                let is_deferred = Block::get_custom_data(predecessor, block_custom_data_kind::kDeferredInSchedule) != 0
                    || IsUnlikelySuccessor(predecessor, block, graph);
                Block::set_custom_data(block, is_deferred as u32, block_custom_data_kind::kDeferredInSchedule);
            } else {
                Block::set_custom_data(block, true as u32, block_custom_data_kind::kDeferredInSchedule);
                while !predecessor.is_null() {
                    // If there is a single predecessor that is not deferred, then block is
                    // also not deferred.
                    if Block::get_custom_data(predecessor, block_custom_data_kind::kDeferredInSchedule) == 0 {
                        Block::set_custom_data(block, false as u32, block_custom_data_kind::kDeferredInSchedule);
                        break;
                    }
                    predecessor = Block::NeighboringPredecessor(predecessor);
                }
            }
        }
        DerefPtrIterator::<*mut Block>::op_inc(&raw mut begin_1);
    }
}

impl ProfileApplicationPhase {
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        profile: *const ProfileDataFromFile,
    ) {
        let graph = PipelineData::graph(data);
        // Update hints based on PGO execution counts.
        let range_1 = Graph::AllOperations(graph);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op = Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(&raw mut begin_1);
            let branch = Operation::turboshaft_TryCast_1029_2b969::<
                BranchOp,
                { OperationT::<BranchOp>::turboshaft_opcode_5cf51 },
            >(op);
            if !branch.is_null() {
                let true_block_id = Block::index((*branch).if_true).id();
                let false_block_id = Block::index((*branch).if_false).id();
                let true_count = ProfileDataFromFile::GetExecutedCount(profile, true_block_id as usize);
                let false_count = ProfileDataFromFile::GetExecutedCount(profile, false_block_id as usize);
                if true_count == 0 {
                    (*branch).hint = branch_hint::kFalse;
                } else if false_count == 0 {
                    (*branch).hint = branch_hint::kTrue;
                } else if (*branch).hint != branch_hint::kNone {
                    let max_count = true_count.max(false_count);
                    let min_count = true_count.min(false_count);
                    // This ratio references the existing get_hints script where 40 was an
                    // expirical number. The intention is to clear some inconsistent hint to
                    // not breaking the positioning order unexpectedly. It can be tweaked
                    // further with the block positioning pgo.
                    if max_count < min_count.wrapping_mul(40) {
                        (*branch).hint = branch_hint::kNone;
                    }
                }
            }
            Graph_OperationIterator::<*mut Graph>::turboshaft_op_inc_42595(&raw mut begin_1);
        }
        // Apply PGO block counts.
        let range_2 = Graph::blocks(graph);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while !begin_2.op_eq(end_2) {
            let block = begin_2.op_deref();
            let block_id = Block::index(block).id();
            let count = ProfileDataFromFile::GetExecutedCount(profile, block_id as usize);
            Block::set_pgo_execution_count(block, count);
            DerefPtrIterator::<*mut Block>::op_inc(&raw mut begin_2);
        }
        Graph::set_has_profile(graph);
    }
}

impl SpecialRPOSchedulingPhase {
    pub unsafe fn Run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let graph = PipelineData::graph(data);
        // Compute special RPO order....
        let mut numberer = TurboshaftSpecialRPONumberer::new(graph, temp_zone);
        let _numberer = rt::guard(&raw mut numberer);
        if !PipelineData::graph_has_special_rpo(data) {
            rt::local!(schedule, ZoneVector<u32>);
            TurboshaftSpecialRPONumberer::ComputeSpecialRPO(schedule, &raw mut numberer);
            Graph::ReorderBlocks(graph, base_VectorOf_T_256_de741::<u32>(schedule));
            PipelineData::set_graph_has_special_rpo(data);
        }
        // Determine deferred blocks.
        PropagateDeferred(graph);
    }
}

impl InstructionSelectionPhase {
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        call_descriptor: *const CallDescriptor,
        linkage: *mut Linkage,
        code_tracer: *mut CodeTracer,
    ) -> __Cr_optional_15d95<u8> {
        let graph = PipelineData::graph(data);
        // Initialize an instruction sequence.
        PipelineData::InitializeInstructionComponent(data, call_descriptor);
        // Run the actual instruction selection.
        // For now only ensure a deterministic NaN pattern for Wasm code. The spec
        // does not mandate it, but we want it for differential fuzzing.
        // TODO(353475584): This will have to be refined for Wasm-in-JS inlining.
        rt::local!(selector, InstructionSelector);
        InstructionSelector::ForTurboshaft(
            selector,
            temp_zone,
            Graph::op_id_count(graph) as usize,
            linkage,
            PipelineData::sequence(data),
            graph,
            PipelineData::frame(data),
            if OptimizedCompilationInfo::switch_jump_table(PipelineData::info(data)) {
                InstructionSelector::kEnableSwitchJumpTable
            } else {
                InstructionSelector::kDisableSwitchJumpTable
            },
            OptimizedCompilationInfo::tick_counter(PipelineData::info(data)),
            PipelineData::broker(data),
            PipelineData::max_unoptimized_frame_height(data),
            PipelineData::max_pushed_argument_count(data),
            if OptimizedCompilationInfo::source_positions(PipelineData::info(data)) {
                InstructionSelector::kAllSourcePositions
            } else {
                InstructionSelector::kCallSourcePositions
            },
            CpuFeatures::SupportedFeatures(),
            if (*v8_flags.p()).turbo_instruction_scheduling.to_bool() {
                InstructionSelector::kEnableScheduling
            } else {
                InstructionSelector::kDisableScheduling
            },
            if (*PipelineData::assembler_options(data)).enable_root_relative_access {
                InstructionSelector::kEnableRootsRelativeAddressing
            } else {
                InstructionSelector::kDisableRootsRelativeAddressing
            },
            if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info(data)) {
                InstructionSelector::kEnableTraceTurboJson
            } else {
                InstructionSelector::kDisableTraceTurboJson
            },
            if PipelineData::is_wasm(data) {
                InstructionSelector::kEnsureDeterministicNan
            } else {
                InstructionSelector::kNoDeterministicNan
            },
        );
        let _selector = rt::guard(selector);
        let bailout = InstructionSelector::SelectInstructions(selector);
        if bailout.__Cr_to_bool_const_b2e93() {
            return bailout;
        }
        TraceSequence(
            PipelineData::info(data),
            PipelineData::sequence(data),
            PipelineData::broker(data),
            code_tracer,
            c"after instruction selection".as_ptr(),
        );
        __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
    }
}

/// Compute the special reverse-post-order block ordering, which is essentially
/// a RPO of the graph where loop bodies are contiguous. Properties:
/// 1. If block A is a predecessor of B, then A appears before B in the order,
///    unless B is a loop header and A is in the loop headed at B
///    (i.e. A -> B is a backedge).
/// => If block A dominates block B, then A appears before B in the order.
/// => If block A is a loop header, A appears before all blocks in the loop
///    headed at A.
/// 2. All loops are contiguous in the order (i.e. no intervening blocks that
///    do not belong to the loop.)
/// Note a simple RPO traversal satisfies (1) but not (2).
/// TODO(nicohartmann@): Investigate faster and simpler alternatives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumberer {
    pub graph_: *const Graph,
    pub block_data_: FixedBlockSidetable<TurboshaftSpecialRPONumberer_BlockData>,
    pub loops_: ZoneVector<TurboshaftSpecialRPONumberer_LoopInfo>,
}

impl rt::Destroy for TurboshaftSpecialRPONumberer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumberer) { TurboshaftSpecialRPONumberer::dtor(this) }
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::internal_dtor_fd070(&raw mut (*this).loops_);
    }

    /// Numbering for BasicBlock::rpo_number for this block traversal:
    pub const kBlockOnStack: i32 = -2;

    pub const kBlockVisited1: i32 = -3;

    pub const kBlockVisited2: i32 = -4;

    pub const kBlockUnvisited: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumberer_SpecialRPOStackFrame {
    pub block: *const Block,
    pub index: usize,
    pub successors: base_SmallVector_fb147<*mut Block, 4>,
}

impl TurboshaftSpecialRPONumberer_SpecialRPOStackFrame {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).block = (*p1).block;
        (*this).index = (*p1).index;
        <base_SmallVector_fb147<*mut Block, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 32>(
            &raw mut (*this).successors,
            &raw mut (*p1).successors,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<*mut Block, 4>>::base_dtor_3888b(&raw mut (*this).successors);
    }

    #[inline]
    pub unsafe fn ctor_Block_ptr(
        this: *mut Self,
        block: *const Block,
        index: usize,
        successors: *mut base_SmallVector_fb147<*mut Block, 4>,
    ) {
        (*this).block = block;
        (*this).index = index;
        <base_SmallVector_fb147<*mut Block, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 32>(
            &raw mut (*this).successors,
            successors,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumberer_LoopInfo {
    pub header: *const Block,
    pub outgoing: base_SmallVector_fb147<*const Block, 4>,
    pub members: *mut SparseBitVector,
    pub prev: *mut TurboshaftSpecialRPONumberer_LoopInfo,
    pub end: *const Block,
    pub start: *const Block,
}

impl rt::Destroy for TurboshaftSpecialRPONumberer_LoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumberer_LoopInfo) {
        TurboshaftSpecialRPONumberer_LoopInfo::dtor(this)
    }
}

impl TurboshaftSpecialRPONumberer_LoopInfo {
    #[inline]
    pub unsafe fn turboshaft_ctor_LoopInfo_ref_8a743(this: *mut Self, p1: *const Self) {
        (*this).header = (*p1).header;
        <base_SmallVector_fb147<*const Block, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(
            &raw mut (*this).outgoing,
            &raw const (*p1).outgoing,
        );
        (*this).members = (*p1).members;
        (*this).prev = (*p1).prev;
        (*this).end = (*p1).end;
        (*this).start = (*p1).start;
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_LoopInfo_ref_98742(this: *mut Self, p1: *mut Self) {
        (*this).header = (*p1).header;
        <base_SmallVector_fb147<*const Block, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 32>(
            &raw mut (*this).outgoing,
            &raw mut (*p1).outgoing,
        );
        (*this).members = (*p1).members;
        (*this).prev = (*p1).prev;
        (*this).end = (*p1).end;
        (*this).start = (*p1).start;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<*const Block, 4>>::base_dtor_3888b(&raw mut (*this).outgoing);
    }

    #[inline]
    pub unsafe fn AddOutgoing(this: *mut Self, zone: *mut Zone, block: *const Block) {
        <base_SmallVector_fb147<*const Block, 4>>::base_push_back_T_935c9(&raw mut (*this).outgoing, block);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumberer_BlockData {
    pub rpo_number: i32,
    pub loop_number: usize,
    pub rpo_next: *const Block,
}

impl TurboshaftSpecialRPONumberer_BlockData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            rpo_number: TurboshaftSpecialRPONumberer::kBlockUnvisited,
            loop_number: Self::kNoLoopNumber,
            rpo_next: std::ptr::null::<Block>(),
        }
    }

    pub const kNoLoopNumber: usize = usize::MAX;
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn new(graph: *const Graph, zone: *mut Zone) -> Self {
        Self {
            graph_: graph,
            block_data_:
                FixedBlockSidetable::<TurboshaftSpecialRPONumberer_BlockData>::turboshaft_new_usize_Zone_ptr_b923c(
                    Graph::block_count(graph) as usize,
                    zone,
                ),
            loops_: ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::new(zone),
        }
    }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self, block: *const Block) -> i32 {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex_const(
            &raw const (*this).block_data_.base,
            Block::index(block),
        ))
        .rpo_number
    }

    #[inline]
    pub unsafe fn set_rpo_number(this: *mut Self, block: *const Block, rpo_number: i32) {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(
            &raw mut (*this).block_data_.base,
            Block::index(block),
        ))
        .rpo_number = rpo_number;
    }

    #[inline]
    pub unsafe fn has_loop_number(this: *const Self, block: *const Block) -> bool {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex_const(
            &raw const (*this).block_data_.base,
            Block::index(block),
        ))
        .loop_number
            != TurboshaftSpecialRPONumberer_BlockData::kNoLoopNumber
    }

    #[inline]
    pub unsafe fn loop_number(this: *const Self, block: *const Block) -> usize {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex_const(
            &raw const (*this).block_data_.base,
            Block::index(block),
        ))
        .loop_number
    }

    #[inline]
    pub unsafe fn set_loop_number(this: *mut Self, block: *const Block, loop_number: usize) {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(
            &raw mut (*this).block_data_.base,
            Block::index(block),
        ))
        .loop_number = loop_number;
    }

    #[inline]
    pub unsafe fn PushFront(this: *mut Self, head: *const Block, block: *const Block) -> *const Block {
        (*FixedSidetable::<TurboshaftSpecialRPONumberer_BlockData, BlockIndex>::op_index_BlockIndex(
            &raw mut (*this).block_data_.base,
            Block::index(block),
        ))
        .rpo_next = head;
        block
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ZoneVector::<TurboshaftSpecialRPONumberer_LoopInfo>::zone(&raw const (*this).loops_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileApplicationPhase {
    pub _empty: u8,
}

impl ProfileApplicationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftProfileApplication".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftProfileApplication".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPOSchedulingPhase {
    pub _empty: u8,
}

impl SpecialRPOSchedulingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftSpecialRPOScheduling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftSpecialRPOScheduling".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionPhase {
    pub _empty: u8,
}

impl InstructionSelectionPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTurboshaftInstructionSelection".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurboshaftInstructionSelection".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        }
    }
}
