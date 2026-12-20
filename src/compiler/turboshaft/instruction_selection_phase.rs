// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-phase.cc, src/compiler/turboshaft/instruction-selection-phase.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::ios::ios_base;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::src::base::iterator::{DerefPtrIterator, iterator_range};
use crate::src::base::logging::check;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::vector_of;
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::backend::instruction::{InstructionSequence, print_instruction_sequence};
use crate::src::compiler::backend::instruction_selector::{
    EnableRootsRelativeAddressing, EnableScheduling, EnableSwitchJumpTable, EnableTraceTurboJson,
    EnsureDeterministicNan, InstructionSelector, SourcePositionMode,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::turbofan_graph_visualizer::{
    InstructionSequenceAsJSON, TurboJsonFile, print_instruction_sequence_as_json,
};
use crate::src::compiler::turboshaft::block_instrumentation_phase::{PhaseName, Run, SynchronizationPointName};
use crate::src::compiler::turboshaft::graph::{Block, CustomDataKind, Graph, OperationIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::BlockIndex;
use crate::src::compiler::turboshaft::operations::{
    BranchOp, Operation, OperationT, is_unlikely_successor, successor_blocks_block,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVectorBlock};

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
    pub graph: *const Graph,
    pub block_data: FixedBlockSidetable<TurboshaftSpecialRPONumbererBlockData>,
    pub loops: ZoneVector<TurboshaftSpecialRPONumbererLoopInfo>,
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::destroy(&raw mut (*this).loops);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    pub block: *const Block,
    pub index: usize,
    pub successors: SmallVector<*mut Block, 4>,
}

impl TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        block: *const Block,
        index: usize,
        successors: *mut SmallVector<*mut Block, 4>,
    ) {
        (*this).block = block;
        (*this).index = index;
        <SmallVector<*mut Block, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(&raw mut (*this).successors, successors);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererLoopInfo {
    pub header: *const Block,
    pub outgoing: SmallVector<*const Block, 4>,
    pub members: *mut SparseBitVector,
    pub prev: *mut TurboshaftSpecialRPONumbererLoopInfo,
    pub end: *const Block,
    pub start: *const Block,
}

impl TurboshaftSpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn add_outgoing(this: *mut Self, zone: *mut Zone, block: *const Block) {
        <SmallVector<*const Block, 4>>::push_back(&raw mut (*this).outgoing, block);
    }
}

impl rt::Destroy for TurboshaftSpecialRPONumbererLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumbererLoopInfo) {
        TurboshaftSpecialRPONumbererLoopInfo::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererBlockData {
    pub rpo_number: i32,
    pub loop_number: usize,
    pub rpo_next: *const Block,
}

impl TurboshaftSpecialRPONumbererBlockData {
    pub const NO_LOOP_NUMBER: usize = usize::MAX;
}

impl TurboshaftSpecialRPONumberer {
    /// Numbering for BasicBlock::rpo_number for this block traversal:
    pub const BLOCK_ON_STACK: i32 = -2;

    pub const BLOCK_VISITED1: i32 = -3;

    pub const BLOCK_VISITED2: i32 = -4;

    pub const BLOCK_UNVISITED: i32 = -1;
}

impl TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).block = (*p1).block;
        (*this).index = (*p1).index;
        <SmallVector<*mut Block, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(
            &raw mut (*this).successors,
            &raw mut (*p1).successors,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<*mut Block, 4>>::destroy(&raw mut (*this).successors); }
}

impl TurboshaftSpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).header = (*p1).header;
        <SmallVector<*const Block, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(
            &raw mut (*this).outgoing,
            &raw const (*p1).outgoing,
        );
        (*this).members = (*p1).members;
        (*this).prev = (*p1).prev;
        (*this).end = (*p1).end;
        (*this).start = (*p1).start;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).header = (*p1).header;
        <SmallVector<*const Block, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(
            &raw mut (*this).outgoing,
            &raw mut (*p1).outgoing,
        );
        (*this).members = (*p1).members;
        (*this).prev = (*p1).prev;
        (*this).end = (*p1).end;
        (*this).start = (*p1).start;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<*const Block, 4>>::destroy(&raw mut (*this).outgoing); }
}

impl TurboshaftSpecialRPONumbererBlockData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            rpo_number: TurboshaftSpecialRPONumberer::BLOCK_UNVISITED,
            loop_number: Self::NO_LOOP_NUMBER,
            rpo_next: std::ptr::null::<Block>(),
        }
    }
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn new(graph: *const Graph, zone: *mut Zone) -> Self {
        Self {
            graph,
            block_data: FixedBlockSidetable::<TurboshaftSpecialRPONumbererBlockData>::new(
                Graph::block_count(graph) as usize,
                zone,
            ),
            loops: ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::new(zone),
        }
    }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self, block: *const Block) -> i32 {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index_const(
            &raw const (*this).block_data.base,
            Block::index(block),
        ))
        .rpo_number
    }

    #[inline]
    pub unsafe fn set_rpo_number(this: *mut Self, block: *const Block, rpo_number: i32) {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
            &raw mut (*this).block_data.base,
            Block::index(block),
        ))
        .rpo_number = rpo_number;
    }

    #[inline]
    pub unsafe fn has_loop_number(this: *const Self, block: *const Block) -> bool {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index_const(
            &raw const (*this).block_data.base,
            Block::index(block),
        ))
        .loop_number
            != TurboshaftSpecialRPONumbererBlockData::NO_LOOP_NUMBER
    }

    #[inline]
    pub unsafe fn loop_number(this: *const Self, block: *const Block) -> usize {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index_const(
            &raw const (*this).block_data.base,
            Block::index(block),
        ))
        .loop_number
    }

    #[inline]
    pub unsafe fn set_loop_number(this: *mut Self, block: *const Block, loop_number: usize) {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
            &raw mut (*this).block_data.base,
            Block::index(block),
        ))
        .loop_number = loop_number;
    }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, head: *const Block, block: *const Block) -> *const Block {
        (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
            &raw mut (*this).block_data.base,
            Block::index(block),
        ))
        .rpo_next = head;
        block
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::zone(&raw const (*this).loops)
    }
}

impl rt::Destroy for TurboshaftSpecialRPONumberer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumberer) { TurboshaftSpecialRPONumberer::destroy(this) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl ConstructCopy<*mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TurboshaftSpecialRPONumbererSpecialRPOStackFrame
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        TurboshaftSpecialRPONumbererSpecialRPOStackFrame::construct_move(this, p1)
    }
}

impl Destroy for TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TurboshaftSpecialRPONumbererSpecialRPOStackFrame::destroy(this) }
}

impl ConstructCopy<*const TurboshaftSpecialRPONumbererLoopInfo, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TurboshaftSpecialRPONumbererLoopInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TurboshaftSpecialRPONumbererLoopInfo::construct_copy(this, p1)
    }
}

impl ConstructCopy<*mut TurboshaftSpecialRPONumbererLoopInfo, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for TurboshaftSpecialRPONumbererLoopInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        TurboshaftSpecialRPONumbererLoopInfo::construct_move(this, p1)
    }
}

impl Destroy for TurboshaftSpecialRPONumbererLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TurboshaftSpecialRPONumbererLoopInfo::destroy(this) }
}

impl New for TurboshaftSpecialRPONumbererBlockData {
    #[inline(always)]
    unsafe fn new() -> Self { TurboshaftSpecialRPONumbererBlockData::new() }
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftProfileApplication".as_ptr(),
            __size: 28,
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftSpecialRPOScheduling".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        }
    }
}

impl PhaseName for SpecialRPOSchedulingPhase {
    #[inline(always)]
    unsafe fn phase_name() -> *const i8 { SpecialRPOSchedulingPhase::phase_name() }
}

impl SynchronizationPointName for SpecialRPOSchedulingPhase {
    #[inline(always)]
    unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        SpecialRPOSchedulingPhase::synchronization_point_name()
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
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"TurboshaftInstructionSelection".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        }
    }
}

pub unsafe fn trace_sequence(
    info: *mut OptimizedCompilationInfo,
    sequence: *mut InstructionSequence,
    broker: *mut JSHeapBroker,
    code_tracer: *mut CodeTracer,
    phase_name: *const i8,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(broker, true));
        rt::object!(json_of = TurboJsonFile::construct(info, ios_base::APP));
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_instruction_sequence_as_json(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(json_of as *mut basic_ostream, c"{\"name\":\"".as_ptr()),
                                            phase_name,
                                        ),
                                        c"\",\"type\":\"sequence\"".as_ptr(),
                                    ),
                                    c",\"blocks\":".as_ptr(),
                                ),
                                &InstructionSequenceAsJSON { sequence: sequence },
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
        rt::object!(scope = UnparkedScopeIfNeeded::construct(broker, true));
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_instruction_sequence(
            print_str(
                print_str(
                    print_str(StreamScope::stream(tracing_scope), c"----- Instruction sequence ".as_ptr()),
                    phase_name,
                ),
                c" -----\n".as_ptr(),
            ),
            sequence,
        );
    }
}

impl TurboshaftSpecialRPONumberer {
    pub unsafe fn compute_special_rpo(ret: *mut ZoneVector<u32>, this: *mut Self) {
        rt::scoped!(
            ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
            stack = ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::new(Self::zone(this))
        );
        let mut backedges = ZoneVectorBlock::new(Self::zone(this));
        // Determined empirically on a large Wasm module. Since they are allocated
        // only once per function compilation, the memory usage is not critical.
        ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::reserve_4(&raw mut stack, 64);
        ZoneVectorBlock::reserve_2(&raw mut backedges, 32);
        let mut num_loops: usize = 0;
        let push = ComputeSpecialRPOClosure { this_: this, stack: &raw mut stack };
        let entry = Graph::start_block_const((*this).graph);
        // Find correct insertion point within existing order.
        let mut order: *const Block = std::ptr::null::<Block>();
        ComputeSpecialRPOClosure::call(&raw const push, Graph::start_block_const((*this).graph));
        while !ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::empty(&raw const stack) {
            let frame = ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::back(&raw mut stack);
            if (*frame).index < <SmallVector<*mut Block, 4>>::size(&raw const (*frame).successors) {
                // Process the next successor.
                let v = (*frame).index;
                (*frame).index = v.wrapping_add(1);
                let mut succ = *<SmallVector<*mut Block, 4>>::index(&raw mut (*frame).successors, v) as *const Block;
                if Self::rpo_number(this, succ) == Self::BLOCK_VISITED1 {
                    continue;
                }
                if Self::rpo_number(this, succ) == Self::BLOCK_ON_STACK {
                    // The successor is on the stack, so this is a backedge (cycle).
                    ZoneVectorBlock::emplace_back_ptr_ref(
                        &raw mut backedges,
                        &raw mut (*frame).block,
                        &mut (*frame).index.wrapping_sub(1),
                    );
                    // Assign a new loop number to the header.
                    Self::set_loop_number(this, succ, num_loops);
                    num_loops = num_loops.wrapping_add(1);
                } else {
                    // Push the successor onto the stack.
                    ComputeSpecialRPOClosure::call(&raw const push, succ);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = Self::push_front(this, order, (*frame).block);
                Self::set_rpo_number(this, (*frame).block, Self::BLOCK_VISITED1);
                ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::pop_back_special_rpo_stack_frame(
                    &raw mut stack,
                );
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops == 0 {
            Self::compute_block_permutation(ret, this, entry);
            return;
        }
        // Otherwise, compute the loop information from the backedges in order
        // to perform a traversal that groups loop bodies together.
        Self::compute_loop_info(this, num_loops, &raw mut backedges);
        // Initialize the "loop stack". We assume that the entry cannot be a loop
        // header.
        check!(!Self::has_loop_number(this, entry), c"!has_loop_number(entry)");
        let mut loop_: *mut TurboshaftSpecialRPONumbererLoopInfo =
            std::ptr::null_mut::<TurboshaftSpecialRPONumbererLoopInfo>();
        order = std::ptr::null::<Block>();
        // Perform an iterative post-order traversal, visiting loop bodies before
        // edges that lead out of loops. Visits each block once, but linking loop
        // sections together is linear in the loop size, so overall is
        // O(|B| + max(loop_depth) * max(|loop|))
        ComputeSpecialRPOClosure::call(&raw const push, Graph::start_block_const((*this).graph));
        while !ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::empty(&raw const stack) {
            let frame = ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::back(&raw mut stack);
            let block = (*frame).block;
            let mut succ: *const Block = std::ptr::null::<Block>();
            if (*frame).index < <SmallVector<*mut Block, 4>>::size(&raw const (*frame).successors) {
                // Process the next normal successor.
                let v = (*frame).index;
                (*frame).index = v.wrapping_add(1);
                succ = *<SmallVector<*mut Block, 4>>::index(&raw mut (*frame).successors, v);
            } else if Self::has_loop_number(this, block) {
                // Process additional outgoing edges from the loop header.
                if Self::rpo_number(this, block) == Self::BLOCK_ON_STACK {
                    // Finish the loop body the first time the header is left on the
                    // stack.
                    (*loop_).start = Self::push_front(this, order, block);
                    order = (*loop_).end;
                    Self::set_rpo_number(this, block, Self::BLOCK_VISITED2);
                    // Pop the loop stack and continue visiting outgoing edges within
                    // the context of the outer loop, if any.
                    loop_ = (*loop_).prev;
                    // We leave the loop header on the stack; the rest of this iteration
                    // and later iterations will go through its outgoing edges list.
                }
                // Use the next outgoing edge if there are any.
                let outgoing_index =
                    (*frame).index.wrapping_sub(<SmallVector<*mut Block, 4>>::size(&raw const (*frame).successors));
                let info = ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(
                    &raw mut (*this).loops,
                    Self::loop_number(this, block),
                );
                if block != entry && outgoing_index < <SmallVector<*const Block, 4>>::size(&raw const (*info).outgoing)
                {
                    succ = *<SmallVector<*const Block, 4>>::index(&raw mut (*info).outgoing, outgoing_index);
                    (*frame).index = (*frame).index.wrapping_add(1);
                }
            }
            if !succ.is_null() {
                // Process the next successor.
                if Self::rpo_number(this, succ) == Self::BLOCK_ON_STACK {
                    continue;
                }
                if Self::rpo_number(this, succ) == Self::BLOCK_VISITED2 {
                    continue;
                }
                if !loop_.is_null() && !SparseBitVector::contains((*loop_).members, Block::index(succ).id() as i32) {
                    // The successor is not in the current loop or any nested loop.
                    // Add it to the outgoing edges of this loop and visit it later.
                    TurboshaftSpecialRPONumbererLoopInfo::add_outgoing(loop_, Self::zone(this), succ);
                } else {
                    // Push the successor onto the stack.
                    ComputeSpecialRPOClosure::call(&raw const push, succ);
                    if Self::has_loop_number(this, succ) {
                        // Push the inner loop onto the loop stack.
                        let next = ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(
                            &raw mut (*this).loops,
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
                    let info = ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(
                        &raw mut (*this).loops,
                        Self::loop_number(this, block),
                    );
                    let mut b = (*info).start;
                    loop {
                        if (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
                            &raw mut (*this).block_data.base,
                            Block::index(b),
                        ))
                        .rpo_next
                            == (*info).end
                        {
                            Self::push_front(this, order, b);
                            (*info).end = order;
                            break;
                        }
                        b = (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
                            &raw mut (*this).block_data.base,
                            Block::index(b),
                        ))
                        .rpo_next;
                    }
                    order = (*info).start;
                } else {
                    // Pop a single node off the stack and add it to the order.
                    order = Self::push_front(this, order, block);
                    Self::set_rpo_number(this, block, Self::BLOCK_VISITED2);
                }
                ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::pop_back_special_rpo_stack_frame(
                    &raw mut stack,
                );
            }
        }
        Self::compute_block_permutation(ret, this, entry);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeSpecialRPOClosure {
    pub this_: *mut TurboshaftSpecialRPONumberer,
    pub stack: *mut ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
}

impl ComputeSpecialRPOClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut block: *const Block) {
        rt::object!(SmallVector<*mut Block, 4>, succs = successor_blocks_block(block, (*(*this).this_).graph));
        ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::emplace_back_i32(
            (*this).stack,
            &raw mut block,
            &mut 0,
            succs,
        );
        TurboshaftSpecialRPONumberer::set_rpo_number(
            (*this).this_,
            block,
            TurboshaftSpecialRPONumberer::BLOCK_ON_STACK,
        );
    }
}

impl TurboshaftSpecialRPONumberer {
    /// Computes loop membership from the backedges of the control flow graph.
    pub unsafe fn compute_loop_info(this: *mut Self, num_loops: usize, backedges: *mut ZoneVectorBlock) {
        let mut stack = ZoneVector::<*const Block>::new(Self::zone(this));
        // Extend loop information vector.
        {
            rt::temp!(t, TurboshaftSpecialRPONumbererLoopInfo);
            let v = t.p();
            (*v).header = std::ptr::null::<Block>();
            (*v).outgoing = rt::zeroed!(SmallVector<*const Block, 4>);
            <SmallVector<*const Block, 4>>::construct_5(&raw mut (*v).outgoing);
            (*v).members = std::ptr::null_mut::<SparseBitVector>();
            (*v).prev = std::ptr::null_mut::<TurboshaftSpecialRPONumbererLoopInfo>();
            (*v).end = std::ptr::null::<Block>();
            (*v).start = std::ptr::null::<Block>();
            ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::resize_with_value_loop_info(
                &raw mut (*this).loops,
                num_loops,
                t.live(),
            );
        }
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * |loop|)
        for at_1 in rt::each(ZoneVectorBlock::begin(backedges), ZoneVectorBlock::end(backedges)) {
            let pair { first: backedge, second: header_index } = *at_1;
            let header: *const Block = {
                rt::temp!(t_2, SmallVector<*mut Block, 4>);
                successor_blocks_block(t_2.p(), backedge, (*this).graph);
                *<SmallVector<*mut Block, 4>>::index(t_2.live(), header_index)
            };
            let loop_num = Self::loop_number(this, header);
            (*ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).header =
                header;
            (*ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num)).members =
                Zone::make::<SparseBitVector>(Self::zone(this), SparseBitVector::new(Self::zone(this)));
            if backedge != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                SparseBitVector::add(
                    (*ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(&raw mut (*this).loops, loop_num))
                        .members,
                    Block::index(backedge).id() as i32,
                );
                ZoneVector::<*const Block>::push_back(&raw mut stack, &raw const backedge);
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while !ZoneVector::<*const Block>::empty(&raw const stack) {
                let block = *ZoneVector::<*const Block>::back(&raw mut stack);
                ZoneVector::<*const Block>::pop_back(&raw mut stack);
                let range = Block::predecessors_iterable(block);
                let mut begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let pred = begin.deref();
                    if pred != header {
                        if !SparseBitVector::contains(
                            (*ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(
                                &raw mut (*this).loops,
                                loop_num,
                            ))
                            .members,
                            Block::index(pred).id() as i32,
                        ) {
                            SparseBitVector::add(
                                (*ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::index(
                                    &raw mut (*this).loops,
                                    loop_num,
                                ))
                                .members,
                                Block::index(pred).id() as i32,
                            );
                            ZoneVector::<*const Block>::push_back(&raw mut stack, &raw const pred);
                        }
                    }
                    PredecessorIterator::inc(&raw mut begin);
                }
            }
        }
    }

    pub unsafe fn compute_block_permutation(ret: *mut ZoneVector<u32>, this: *mut Self, entry: *const Block) {
        *ret = ZoneVector::<u32>::with_size_u32(Graph::block_count((*this).graph) as usize, Self::zone(this));
        let mut i: usize = 0;
        let mut b = entry;
        while !b.is_null() {
            let v = i;
            i = v.wrapping_add(1);
            *ZoneVector::<u32>::index(ret, v) = Block::index(b).id();
            b = (*FixedSidetable::<TurboshaftSpecialRPONumbererBlockData, BlockIndex>::index(
                &raw mut (*this).block_data.base,
                Block::index(b),
            ))
            .rpo_next;
        }
    }
}

pub unsafe fn propagate_deferred(graph: *mut Graph) {
    Block::set_custom_data(Graph::start_block(graph), 0, CustomDataKind::DeferredInSchedule);
    let range = Graph::blocks(graph);
    let mut begin = range.begin();
    let end = range.end();
    while !begin.eq(end) {
        let block = begin.deref();
        let mut predecessor = Block::last_predecessor(block) as *const Block;
        if !predecessor.is_null() {
            if Block::is_loop(block) {
                // We only consider the forward edge for loop headers.
                predecessor = Block::neighboring_predecessor(predecessor);
                Block::set_custom_data(
                    block,
                    Block::get_custom_data(predecessor, CustomDataKind::DeferredInSchedule),
                    CustomDataKind::DeferredInSchedule,
                );
            } else if Block::neighboring_predecessor(predecessor).is_null() {
                // This block has only a single predecessor. Due to edge-split form, those
                // are the only blocks that can be the target of a branch-like op which
                // might potentially provide a BranchHint to defer this block.
                let is_deferred = Block::get_custom_data(predecessor, CustomDataKind::DeferredInSchedule) != 0
                    || is_unlikely_successor(predecessor, block, graph);
                Block::set_custom_data(block, is_deferred as u32, CustomDataKind::DeferredInSchedule);
            } else {
                Block::set_custom_data(block, true as u32, CustomDataKind::DeferredInSchedule);
                while !predecessor.is_null() {
                    // If there is a single predecessor that is not deferred, then block is
                    // also not deferred.
                    if Block::get_custom_data(predecessor, CustomDataKind::DeferredInSchedule) == 0 {
                        Block::set_custom_data(block, false as u32, CustomDataKind::DeferredInSchedule);
                        break;
                    }
                    predecessor = Block::neighboring_predecessor(predecessor);
                }
            }
        }
        DerefPtrIterator::<*mut Block>::inc(&raw mut begin);
    }
}

impl ProfileApplicationPhase {
    pub unsafe fn run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        profile: *const ProfileDataFromFile,
    ) {
        let graph = PipelineData::graph(data);
        // Update hints based on PGO execution counts.
        let range = Graph::all_operations(graph);
        let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*mut Graph>::deref(&raw mut begin);
            let branch = Operation::try_cast_mut::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(op);
            if !branch.is_null() {
                let true_block_id = Block::index((*branch).if_true).id();
                let false_block_id = Block::index((*branch).if_false).id();
                let true_count = ProfileDataFromFile::get_executed_count(profile, true_block_id as usize);
                let false_count = ProfileDataFromFile::get_executed_count(profile, false_block_id as usize);
                if true_count == 0 {
                    (*branch).hint = BranchHint::False;
                } else if false_count == 0 {
                    (*branch).hint = BranchHint::True;
                } else if !matches!((*branch).hint, BranchHint::None) {
                    let max_count = true_count.max(false_count);
                    let min_count = true_count.min(false_count);
                    // This ratio references the existing get_hints script where 40 was an
                    // expirical number. The intention is to clear some inconsistent hint to
                    // not breaking the positioning order unexpectedly. It can be tweaked
                    // further with the block positioning pgo.
                    if max_count < min_count.wrapping_mul(40) {
                        (*branch).hint = BranchHint::None;
                    }
                }
            }
            OperationIterator::<*mut Graph>::inc(&raw mut begin);
        }
        // Apply PGO block counts.
        let range_2 = Graph::blocks(graph);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !begin_2.eq(end_2) {
            let block = begin_2.deref();
            let block_id = Block::index(block).id();
            let count = ProfileDataFromFile::get_executed_count(profile, block_id as usize);
            Block::set_pgo_execution_count(block, count);
            DerefPtrIterator::<*mut Block>::inc(&raw mut begin_2);
        }
        Graph::set_has_profile(graph);
    }
}

impl SpecialRPOSchedulingPhase {
    pub unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        let graph = PipelineData::graph(data);
        // Compute special RPO order....
        rt::scoped!(TurboshaftSpecialRPONumberer, numberer = TurboshaftSpecialRPONumberer::new(graph, temp_zone));
        if !PipelineData::graph_has_special_rpo(data) {
            rt::local!(
                ZoneVector<u32>,
                schedule = TurboshaftSpecialRPONumberer::compute_special_rpo(&raw mut numberer)
            );
            Graph::reorder_blocks(graph, vector_of::<ZoneVector<u32>, u32>(schedule));
            PipelineData::set_graph_has_special_rpo(data);
        }
        // Determine deferred blocks.
        propagate_deferred(graph);
    }
}

impl Run for SpecialRPOSchedulingPhase {
    #[inline(always)]
    unsafe fn run(this: *mut Self, data: *mut PipelineData, temp_zone: *mut Zone) {
        SpecialRPOSchedulingPhase::run(this, data, temp_zone)
    }
}

impl InstructionSelectionPhase {
    pub unsafe fn run(
        this: *mut Self,
        data: *mut PipelineData,
        temp_zone: *mut Zone,
        call_descriptor: *const CallDescriptor,
        linkage: *mut Linkage,
        code_tracer: *mut CodeTracer,
    ) -> optional<BailoutReason> {
        let graph = PipelineData::graph(data);
        // Initialize an instruction sequence.
        PipelineData::initialize_instruction_component(data, call_descriptor);
        // Run the actual instruction selection.
        // For now only ensure a deterministic NaN pattern for Wasm code. The spec
        // does not mandate it, but we want it for differential fuzzing.
        // TODO(353475584): This will have to be refined for Wasm-in-JS inlining.
        rt::object!(
            selector = InstructionSelector::for_turboshaft(
                temp_zone,
                Graph::op_id_count(graph) as usize,
                linkage,
                PipelineData::sequence(data),
                graph,
                PipelineData::frame(data),
                if OptimizedCompilationInfo::switch_jump_table(PipelineData::info(data)) {
                    EnableSwitchJumpTable::EnableSwitchJumpTable
                } else {
                    EnableSwitchJumpTable::DisableSwitchJumpTable
                },
                OptimizedCompilationInfo::tick_counter(PipelineData::info(data)),
                PipelineData::broker(data),
                PipelineData::max_unoptimized_frame_height(data),
                PipelineData::max_pushed_argument_count(data),
                if OptimizedCompilationInfo::source_positions(PipelineData::info(data)) {
                    SourcePositionMode::AllSourcePositions
                } else {
                    SourcePositionMode::CallSourcePositions
                },
                CpuFeatures::supported_features(),
                if (*V8_FLAGS.p()).turbo_instruction_scheduling.to_bool() {
                    EnableScheduling::EnableScheduling
                } else {
                    EnableScheduling::DisableScheduling
                },
                if (*PipelineData::assembler_options(data)).enable_root_relative_access {
                    EnableRootsRelativeAddressing::EnableRootsRelativeAddressing
                } else {
                    EnableRootsRelativeAddressing::DisableRootsRelativeAddressing
                },
                if OptimizedCompilationInfo::trace_turbo_json(PipelineData::info(data)) {
                    EnableTraceTurboJson::EnableTraceTurboJson
                } else {
                    EnableTraceTurboJson::DisableTraceTurboJson
                },
                if PipelineData::is_wasm(data) {
                    EnsureDeterministicNan::EnsureDeterministicNan
                } else {
                    EnsureDeterministicNan::NoDeterministicNan
                }
            )
        );
        let bailout = InstructionSelector::select_instructions(selector);
        if bailout.to_bool() {
            return bailout;
        }
        trace_sequence(
            PipelineData::info(data),
            PipelineData::sequence(data),
            PipelineData::broker(data),
            code_tracer,
            c"after instruction selection".as_ptr(),
        );
        optional::<BailoutReason>::from_nullopt_t_bailout_reason(NULLOPT)
    }
}
