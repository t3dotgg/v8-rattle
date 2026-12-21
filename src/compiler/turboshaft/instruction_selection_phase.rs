// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-phase.cc, src/compiler/turboshaft/instruction-selection-phase.h

use crate::include::v8_maybe::New;
use crate::lib::ios::ios_base;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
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
use crate::src::compiler::turboshaft::graph::{Block, CustomDataKind, Graph};
use crate::src::compiler::turboshaft::operations::{BranchOp, OperationT, is_unlikely_successor, successor_blocks_block};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::sidetable::FixedBlockSidetable;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::diagnostics::code_tracer::{CodeTracer, StreamScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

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
    pub graph: Ptr<Graph>,
    pub block_data: FixedBlockSidetable<TurboshaftSpecialRPONumbererBlockData>,
    pub loops: ZoneVector<TurboshaftSpecialRPONumbererLoopInfo>,
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn destroy(&self) { self.loops.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    pub block: Ptr<Block>,
    pub index: usize,
    pub successors: SmallVector<Ptr<Block>, 4>,
}

impl TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
    #[inline]
    pub unsafe fn construct(&self, block: Ptr<Block>, index: usize, successors: Ptr<SmallVector<Ptr<Block>, 4>>) {
        self.m().block = block;
        self.m().index = index;
        self.successors.construct_move::<{ INLINE_SIZE_4 }, 32>(successors);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererLoopInfo {
    pub header: Ptr<Block>,
    pub outgoing: SmallVector<Ptr<Block>, 4>,
    pub members: Ptr<SparseBitVector>,
    pub prev: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
    pub end: Ptr<Block>,
    pub start: Ptr<Block>,
}

impl TurboshaftSpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn add_outgoing(&self, zone: Ptr<Zone>, block: Ptr<Block>) { self.outgoing.push_back(block); }
}

impl rt::Destroy for TurboshaftSpecialRPONumbererLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumbererLoopInfo) {
        TurboshaftSpecialRPONumbererLoopInfo::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSpecialRPONumbererBlockData {
    pub rpo_number: i32,
    pub loop_number: usize,
    pub rpo_next: Ptr<Block>,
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
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().block = other.block;
        self.m().index = other.index;
        self.successors.construct_move::<{ INLINE_SIZE_4 }, 32>(other.successors.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.successors.destroy(); }
}

impl TurboshaftSpecialRPONumbererLoopInfo {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().header = other.header;
        self.outgoing.construct_move::<{ INLINE_SIZE_4 }, 32>(other.outgoing.p());
        self.m().members = other.members;
        self.m().prev = other.prev;
        self.m().end = other.end;
        self.m().start = other.start;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().header = other.header;
        self.outgoing.construct_copy::<{ INLINE_SIZE_4 }>(other.outgoing.p());
        self.m().members = other.members;
        self.m().prev = other.prev;
        self.m().end = other.end;
        self.m().start = other.start;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.outgoing.destroy(); }
}

impl TurboshaftSpecialRPONumbererBlockData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            rpo_number: TurboshaftSpecialRPONumberer::BLOCK_UNVISITED,
            loop_number: Self::NO_LOOP_NUMBER,
            rpo_next: Ptr::null(),
        }
    }
}

impl TurboshaftSpecialRPONumberer {
    #[inline]
    pub unsafe fn new(graph: Ptr<Graph>, zone: Ptr<Zone>) -> Self {
        Self {
            graph,
            block_data: FixedBlockSidetable::new(graph.block_count() as usize, zone),
            loops: ZoneVector::new(zone),
        }
    }

    #[inline]
    pub unsafe fn rpo_number(&self, block: Ptr<Block>) -> i32 { self.block_data.index(block.index()).rpo_number }

    #[inline]
    pub unsafe fn set_rpo_number(&self, block: Ptr<Block>, rpo_number: i32) {
        self.block_data.index_mut(block.index()).m().rpo_number = rpo_number;
    }

    #[inline]
    pub unsafe fn has_loop_number(&self, block: Ptr<Block>) -> bool {
        self.block_data.index(block.index()).loop_number != TurboshaftSpecialRPONumbererBlockData::NO_LOOP_NUMBER
    }

    #[inline]
    // DCHECK(has_loop_number(block));
    pub unsafe fn loop_number(&self, block: Ptr<Block>) -> usize { self.block_data.index(block.index()).loop_number }

    #[inline]
    pub unsafe fn set_loop_number(&self, block: Ptr<Block>, loop_number: usize) {
        self.block_data.index_mut(block.index()).m().loop_number = loop_number;
    }

    #[inline]
    pub unsafe fn push_front(&self, head: Ptr<Block>, block: Ptr<Block>) -> Ptr<Block> {
        self.block_data.index_mut(block.index()).m().rpo_next = head;
        block
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.loops.zone() }
}

impl rt::Destroy for TurboshaftSpecialRPONumberer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftSpecialRPONumberer) { TurboshaftSpecialRPONumberer::destroy(&*this) }
}

rt::forward!(TurboshaftSpecialRPONumbererBlockData as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileApplicationPhase {
    pub _empty: u8,
}

impl ProfileApplicationPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftProfileApplication".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftProfileApplication") }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialRPOSchedulingPhase {
    pub _empty: u8,
}

impl SpecialRPOSchedulingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftSpecialRPOScheduling".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftSpecialRPOScheduling") }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionPhase {
    pub _empty: u8,
}

impl InstructionSelectionPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftInstructionSelection".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftInstructionSelection") }
}

pub unsafe fn trace_sequence(
    info: Ptr<OptimizedCompilationInfo>,
    sequence: Ptr<InstructionSequence>,
    broker: Ptr<JSHeapBroker>,
    code_tracer: Ptr<CodeTracer>,
    phase_name: Ptr<i8>,
) {
    if info.trace_turbo_json() {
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
                                        print_str(print_str(json_of.cast(), c"{\"name\":\"".p()), phase_name),
                                        c"\",\"type\":\"sequence\"".p(),
                                    ),
                                    c",\"blocks\":".p(),
                                ),
                                Ptr::to(&mut InstructionSequenceAsJSON { sequence }),
                            ),
                            c",\"register_allocation\":{".p(),
                        ),
                        c"\"fixed_double_live_ranges\": {}".p(),
                    ),
                    c",\"fixed_live_ranges\": {}".p(),
                ),
                c",\"live_ranges\": {}".p(),
            ),
            c"}},\n".p(),
        );
    }
    if info.trace_turbo_graph() {
        rt::object!(scope = UnparkedScopeIfNeeded::construct(broker, true));
        rt::object!(tracing_scope = StreamScope::construct(code_tracer));
        print_instruction_sequence(
            print_str(
                print_str(print_str(tracing_scope.stream(), c"----- Instruction sequence ".p()), phase_name),
                c" -----\n".p(),
            ),
            sequence,
        );
    }
}

impl TurboshaftSpecialRPONumberer {
    pub unsafe fn compute_special_rpo(&self, ret: Ptr<ZoneVector<u32>>) {
        rt::scoped!(
            ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
            stack = ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::new(self.zone())
        );
        let mut backedges = ZoneVector::<pair<Ptr<Block>, usize>>::new(self.zone());
        // Determined empirically on a large Wasm module. Since they are allocated
        // only once per function compilation, the memory usage is not critical.
        stack.reserve(64);
        backedges.reserve(32);
        let mut num_loops: usize = 0;
        let push = {
            let stack = stack.p();
            move |mut block: Ptr<Block>| {
                rt::object!(SmallVector<Ptr<Block>, 4>, succs = successor_blocks_block(block, self.graph));
                stack.emplace_back_block(block.p(), Ptr::to(&mut 0), succs);
                self.set_rpo_number(block, Self::BLOCK_ON_STACK);
            }
        };
        let entry = self.graph.start_block();
        // Find correct insertion point within existing order.
        let mut order: Ptr<Block> = Ptr::null();
        push(self.graph.start_block());
        while !stack.empty() {
            let frame = stack.back_mut();
            if frame.index < frame.successors.size() {
                // Process the next successor.
                let mut succ = *frame.successors.index_mut({
                    let v = frame.index;
                    frame.m().index = v.wrapping_add(1);
                    v
                });
                if self.rpo_number(succ) == Self::BLOCK_VISITED1 {
                    continue;
                }
                if self.rpo_number(succ) == Self::BLOCK_ON_STACK {
                    // The successor is on the stack, so this is a backedge (cycle).
                    rt::dcheck!(frame.index.wrapping_sub(1) == 0);
                    backedges.emplace_back_3::<Ptr<Ptr<Block>>, usize, _, _>(
                        frame.block.p(),
                        Ptr::to(&mut frame.index.wrapping_sub(1)),
                    );
                    // Assign a new loop number to the header.
                    rt::dcheck!(!self.has_loop_number(succ));
                    self.set_loop_number(succ, num_loops);
                    num_loops = num_loops.wrapping_add(1);
                } else {
                    // Push the successor onto the stack.
                    rt::dcheck!(self.rpo_number(succ) == Self::BLOCK_UNVISITED);
                    push(succ);
                }
            } else {
                // Finished with all successors; pop the stack and add the block.
                order = self.push_front(order, frame.block);
                self.set_rpo_number(frame.block, Self::BLOCK_VISITED1);
                stack.pop_back_special_rpo_stack_frame();
            }
        }
        // If no loops were encountered, then the order we computed was correct.
        if num_loops == 0 {
            self.compute_block_permutation(ret, entry);
            return;
        }
        // Otherwise, compute the loop information from the backedges in order
        // to perform a traversal that groups loop bodies together.
        self.compute_loop_info(num_loops, backedges.p());
        // Initialize the "loop stack". We assume that the entry cannot be a loop
        // header.
        check!(!self.has_loop_number(entry), c"!has_loop_number(entry)");
        let mut loop_: Ptr<TurboshaftSpecialRPONumbererLoopInfo> = Ptr::null();
        order = Ptr::null();
        // Perform an iterative post-order traversal, visiting loop bodies before
        // edges that lead out of loops. Visits each block once, but linking loop
        // sections together is linear in the loop size, so overall is
        // O(|B| + max(loop_depth) * max(|loop|))
        // DCHECK(stack.empty());
        push(self.graph.start_block());
        while !stack.empty() {
            let frame = stack.back_mut();
            let mut block = frame.block;
            let mut succ: Ptr<Block> = Ptr::null();
            if frame.index < frame.successors.size() {
                // Process the next normal successor.
                succ = *frame.successors.index_mut({
                    let v = frame.index;
                    frame.m().index = v.wrapping_add(1);
                    v
                });
            } else if self.has_loop_number(block) {
                // Process additional outgoing edges from the loop header.
                if self.rpo_number(block) == Self::BLOCK_ON_STACK {
                    // Finish the loop body the first time the header is left on the
                    // stack.
                    rt::dcheck!(!loop_.is_null());
                    rt::dcheck!(loop_.header == block);
                    loop_.m().start = self.push_front(order, block);
                    order = loop_.end;
                    self.set_rpo_number(block, Self::BLOCK_VISITED2);
                    // Pop the loop stack and continue visiting outgoing edges within
                    // the context of the outer loop, if any.
                    loop_ = loop_.prev;
                    // We leave the loop header on the stack; the rest of this iteration
                    // and later iterations will go through its outgoing edges list.
                }
                // Use the next outgoing edge if there are any.
                let outgoing_index = frame.index.wrapping_sub(frame.successors.size());
                let info = self.loops.index_mut(self.loop_number(block));
                rt::dcheck!(loop_ != info);
                if block != entry && outgoing_index < info.outgoing.size() {
                    succ = *info.outgoing.index_mut(outgoing_index);
                    frame.m().index = frame.index.wrapping_add(1);
                }
            }
            if !succ.is_null() {
                // Process the next successor.
                if self.rpo_number(succ) == Self::BLOCK_ON_STACK {
                    continue;
                }
                if self.rpo_number(succ) == Self::BLOCK_VISITED2 {
                    continue;
                }
                rt::dcheck!(Self::BLOCK_VISITED1 == self.rpo_number(succ));
                if !loop_.is_null() && !loop_.members.contains(succ.index().id() as i32) {
                    // The successor is not in the current loop or any nested loop.
                    // Add it to the outgoing edges of this loop and visit it later.
                    loop_.add_outgoing(self.zone(), succ);
                } else {
                    // Push the successor onto the stack.
                    push(succ);
                    if self.has_loop_number(succ) {
                        // Push the inner loop onto the loop stack.
                        rt::dcheck!(self.loop_number(succ) < num_loops);
                        let next = self.loops.index_mut(self.loop_number(succ));
                        next.m().end = order;
                        next.m().prev = loop_;
                        loop_ = next;
                    }
                }
            } else {
                // Finish with all successors of the current block.
                if self.has_loop_number(block) {
                    // If we are going to pop a loop header, then add its entire body.
                    let info = self.loops.index_mut(self.loop_number(block));
                    let mut b = info.start;
                    loop {
                        if self.block_data.index_mut(b.index()).rpo_next == info.end {
                            self.push_front(order, b);
                            info.m().end = order;
                            break;
                        }
                        b = self.block_data.index_mut(b.index()).rpo_next;
                    }
                    order = info.start;
                } else {
                    // Pop a single node off the stack and add it to the order.
                    order = self.push_front(order, block);
                    self.set_rpo_number(block, Self::BLOCK_VISITED2);
                }
                stack.pop_back_special_rpo_stack_frame();
            }
        }
        self.compute_block_permutation(ret, entry);
    }

    /// Computes loop membership from the backedges of the control flow graph.
    pub unsafe fn compute_loop_info(&self, num_loops: usize, backedges: Ptr<ZoneVector<pair<Ptr<Block>, usize>>>) {
        let stack = ZoneVector::<Ptr<Block>>::new(self.zone());
        // Extend loop information vector.
        {
            rt::temp!(t, TurboshaftSpecialRPONumbererLoopInfo);
            self.loops.resize_with_value_loop_info(num_loops, {
                let v = t.p();
                v.m().header = Ptr::null();
                v.m().outgoing = rt::zeroed!(SmallVector<Ptr<Block>, 4>);
                v.outgoing.construct();
                v.m().members = Ptr::null();
                v.m().prev = Ptr::null();
                v.m().end = Ptr::null();
                v.m().start = Ptr::null();
                t.live()
            });
        }
        // Compute loop membership starting from backedges.
        // O(max(loop_depth) * |loop|)
        for at_1 in rt::each(backedges.begin_mut(), backedges.end_mut()) {
            let pair { first: backedge, second: header_index } = *at_1;
            let header: Ptr<Block> = {
                rt::object!(SmallVector<Ptr<Block>, 4>, t_2 = successor_blocks_block(backedge, self.graph));
                *t_2.index_mut(header_index)
            };
            rt::dcheck!(header.is_loop());
            let loop_num = self.loop_number(header);
            // DCHECK_NULL(loops[loop_num].header);
            self.loops.index_mut(loop_num).m().header = header;
            self.loops.index_mut(loop_num).m().members = self.zone().make(SparseBitVector::new(self.zone()));
            if backedge != header {
                // As long as the header doesn't have a backedge to itself,
                // Push the member onto the queue and process its predecessors.
                // DCHECK(!loops[loop_num].members->Contains(backedge->index().id()));
                (*self.loops.index_mut(loop_num).members).add(backedge.index().id() as i32);
                stack.push_back_copy(backedge.p());
            }
            // Propagate loop membership backwards. All predecessors of M up to the
            // loop header H are members of the loop too. O(|blocks between M and H|).
            while !stack.empty() {
                let block = *stack.back_mut();
                stack.pop_back();
                let range = block.predecessors_iterable();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let pred = begin.deref();
                    if pred != header {
                        if !self.loops.index_mut(loop_num).members.contains(pred.index().id() as i32) {
                            (*self.loops.index_mut(loop_num).members).add(pred.index().id() as i32);
                            stack.push_back_copy(pred.p());
                        }
                    }
                    begin.inc();
                }
            }
        }
    }

    pub unsafe fn compute_block_permutation(&self, ret: Ptr<ZoneVector<u32>>, entry: Ptr<Block>) {
        *ret.m() = ZoneVector::<u32>::with_size_u32(self.graph.block_count() as usize, self.zone());
        let mut i: usize = 0;
        let mut b = entry;
        while !b.is_null() {
            *ret.index_mut({
                let v = i;
                i = v.wrapping_add(1);
                v
            })
            .m() = b.index().id();
            b = self.block_data.index_mut(b.index()).rpo_next;
        }
        rt::dcheck!(i == self.graph.block_count() as usize);
    }
}

pub unsafe fn propagate_deferred(graph: Ptr<Graph>) {
    graph.start_block_mut().set_custom_data(0, CustomDataKind::DeferredInSchedule);
    let range = graph.blocks_mut();
    let begin = range.begin_2();
    let end = range.end_2();
    while !begin.eq(end) {
        let block = begin.deref();
        let mut predecessor = block.last_predecessor();
        if !predecessor.is_null() {
            if block.is_loop() {
                // We only consider the forward edge for loop headers.
                predecessor = predecessor.neighboring_predecessor();
                rt::dcheck!(!predecessor.is_null());
                rt::dcheck!(predecessor.neighboring_predecessor().is_null());
                block.set_custom_data(
                    predecessor.get_custom_data(CustomDataKind::DeferredInSchedule),
                    CustomDataKind::DeferredInSchedule,
                );
            } else if predecessor.neighboring_predecessor().is_null() {
                // This block has only a single predecessor. Due to edge-split form, those
                // are the only blocks that can be the target of a branch-like op which
                // might potentially provide a BranchHint to defer this block.
                let is_deferred = predecessor.get_custom_data(CustomDataKind::DeferredInSchedule) != 0
                    || is_unlikely_successor(predecessor, block, graph);
                block.set_custom_data(is_deferred as u32, CustomDataKind::DeferredInSchedule);
            } else {
                block.set_custom_data(true as u32, CustomDataKind::DeferredInSchedule);
                while !predecessor.is_null() {
                    // If there is a single predecessor that is not deferred, then block is
                    // also not deferred.
                    if predecessor.get_custom_data(CustomDataKind::DeferredInSchedule) == 0 {
                        block.set_custom_data(false as u32, CustomDataKind::DeferredInSchedule);
                        break;
                    }
                    predecessor = predecessor.neighboring_predecessor();
                }
            }
        }
        begin.inc();
    }
}

impl ProfileApplicationPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>, profile: Ptr<ProfileDataFromFile>) {
        let graph = data.graph();
        // Update hints based on PGO execution counts. The register allocator needs
        // them for all blocks that rarely run, not only for those that never ran: a
        // call in a deferred block doesn't make it spill values in front of it.
        //
        // This ratio references the existing get_hints script where 40 was an
        // empirical number. It can be tweaked further with the block positioning pgo.
        let range = graph.all_operations_mut();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let op = begin.deref();
                let branch = op.try_cast_mut::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
                if !branch.is_null() {
                    let true_block_id = branch.if_true.index().id();
                    let false_block_id = branch.if_false.index().id();
                    let true_count = profile.get_executed_count(true_block_id as usize);
                    let false_count = profile.get_executed_count(false_block_id as usize);
                    // Keep the hints of branches that the profile doesn't know.
                    if true_count == 0 && false_count == 0 {
                        break 'next;
                    }
                    if true_count.wrapping_mul(MIN_RATIO_FOR_HINT) <= false_count {
                        branch.m().hint = BranchHint::False;
                    } else if false_count.wrapping_mul(MIN_RATIO_FOR_HINT) <= true_count {
                        branch.m().hint = BranchHint::True;
                    } else {
                        // Clear hints that the profile contradicts, so that they don't break
                        // the positioning order.
                        branch.m().hint = BranchHint::None;
                    }
                }
            }
            begin.inc();
        }
        // Apply PGO block counts.
        let range_2 = graph.blocks_mut();
        let begin_2 = range_2.begin_2();
        let end_2 = range_2.end_2();
        while !begin_2.eq(end_2) {
            let block = begin_2.deref();
            let block_id = block.index().id();
            let count = profile.get_executed_count(block_id as usize);
            block.set_pgo_execution_count(count);
            begin_2.inc();
        }
        graph.set_has_profile();
    }
}

/// Update hints based on PGO execution counts. The register allocator needs
/// them for all blocks that rarely run, not only for those that never ran: a
/// call in a deferred block doesn't make it spill values in front of it.
///
/// This ratio references the existing get_hints script where 40 was an
/// empirical number. It can be tweaked further with the block positioning pgo.
pub const MIN_RATIO_FOR_HINT: usize = 40;

impl SpecialRPOSchedulingPhase {
    pub unsafe fn run(&self, data: Ptr<PipelineData>, temp_zone: Ptr<Zone>) {
        let graph = data.graph();
        // Compute special RPO order....
        rt::scoped!(TurboshaftSpecialRPONumberer, numberer = TurboshaftSpecialRPONumberer::new(graph, temp_zone));
        if !data.graph_has_special_rpo() {
            rt::local!(ZoneVector<u32>, schedule = numberer.compute_special_rpo());
            graph.reorder_blocks(vector_of(schedule));
            data.set_graph_has_special_rpo();
        }
        // Determine deferred blocks.
        propagate_deferred(graph);
    }
}

impl InstructionSelectionPhase {
    pub unsafe fn run(
        &self,
        data: Ptr<PipelineData>,
        temp_zone: Ptr<Zone>,
        call_descriptor: Ptr<CallDescriptor>,
        linkage: Ptr<Linkage>,
        code_tracer: Ptr<CodeTracer>,
    ) -> optional_2<BailoutReason> {
        let graph = data.graph();
        // Initialize an instruction sequence.
        data.initialize_instruction_component(call_descriptor);
        // Run the actual instruction selection.
        // For now only ensure a deterministic NaN pattern for Wasm code. The spec
        // does not mandate it, but we want it for differential fuzzing.
        // TODO(353475584): This will have to be refined for Wasm-in-JS inlining.
        rt::object!(
            selector = InstructionSelector::for_turboshaft(
                temp_zone,
                graph.op_id_count() as usize,
                linkage,
                data.sequence(),
                graph,
                data.frame(),
                if data.info().switch_jump_table() {
                    EnableSwitchJumpTable::EnableSwitchJumpTable
                } else {
                    EnableSwitchJumpTable::DisableSwitchJumpTable
                },
                data.info().tick_counter(),
                data.broker(),
                data.max_unoptimized_frame_height(),
                data.max_pushed_argument_count(),
                if data.info().source_positions() {
                    SourcePositionMode::AllSourcePositions
                } else {
                    SourcePositionMode::CallSourcePositions
                },
                CpuFeatures::supported_features(),
                if V8_FLAGS.turbo_instruction_scheduling.to_value() {
                    EnableScheduling::EnableScheduling
                } else {
                    EnableScheduling::DisableScheduling
                },
                if data.assembler_options().enable_root_relative_access {
                    EnableRootsRelativeAddressing::EnableRootsRelativeAddressing
                } else {
                    EnableRootsRelativeAddressing::DisableRootsRelativeAddressing
                },
                if data.info().trace_turbo_json() {
                    EnableTraceTurboJson::EnableTraceTurboJson
                } else {
                    EnableTraceTurboJson::DisableTraceTurboJson
                },
                if data.is_wasm() {
                    EnsureDeterministicNan::EnsureDeterministicNan
                } else {
                    EnsureDeterministicNan::NoDeterministicNan
                }
            )
        );
        let bailout = selector.select_instructions();
        if bailout.to_bool() {
            return bailout;
        }
        trace_sequence(data.info(), data.sequence(), data.broker(), code_tracer, c"after instruction selection".p());
        optional_2::from_nullopt_t(NULLOPT)
    }
}
