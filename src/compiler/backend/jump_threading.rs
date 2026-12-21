// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/jump-threading.cc, src/compiler/backend/jump-threading.h

use std::marker::PhantomData;
use crate::lib::functional::__hash_impl;
use crate::lib::hash_table::{HashNodeGapJumpRecordRecord, __hash_iterator};
use crate::lib::unordered_map::{UnorderedMapGapJumpRecordRecord, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::src::base::bit_field::FlagsModeField;
use crate::src::base::logging::check_implies;
use crate::src::compiler::backend::instruction::{
    GapPosition, ImmediateOperand, Instruction, InstructionSequence, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsMode};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneUnorderedMapGapJumpRecordRecord, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

/// Forwards jumps to empty basic blocks that end with a second jump to the
/// destination of the second jump, transitively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreading {
    pub _empty: u8,
}

macro_rules! trace {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_JT.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingState {
    pub forwarded: bool,
    pub result: Ptr<ZoneVector<RpoNumber>>,
    pub stack: Ptr<ZoneStack<RpoNumber>>,
}

impl JumpThreadingState {
    #[inline]
    pub unsafe fn clear(&self, count: usize) { self.result.assign(count, Ptr::to(&mut self.unvisited())); }

    #[inline]
    pub unsafe fn push_if_unvisited(&self, num: RpoNumber) {
        if (*self.result.index_mut(num.to_int() as usize)).eq(self.unvisited()) {
            self.stack.push_copy_2(num.p());
            *self.result.index_mut(num.to_int() as usize).m() = self.onstack();
        }
    }

    #[inline]
    pub unsafe fn forward(&self, to: RpoNumber) {
        let from = *self.stack.top_mut_3();
        let to_to = *self.result.index_mut(to.to_int() as usize);
        let mut pop = true;
        if to.eq(from) {
            if FlagValues::TRACE_TURBO_JT.to_value() {
                printf(c"  xx %d\n".p(), rt::va!(from.to_int()));
            }
            *self.result.index_mut(from.to_int() as usize).m() = from;
        } else if to_to.eq(self.unvisited()) {
            if FlagValues::TRACE_TURBO_JT.to_value() {
                printf(c"  fw %d -> %d (recurse)\n".p(), rt::va!(from.to_int(), to.to_int()));
            }
            self.stack.push_copy_2(to.p());
            *self.result.index_mut(to.to_int() as usize).m() = self.onstack();
            pop = false; // recurse.
        } else if to_to.eq(self.onstack()) {
            if FlagValues::TRACE_TURBO_JT.to_value() {
                printf(c"  fw %d -> %d (cycle)\n".p(), rt::va!(from.to_int(), to.to_int()));
            }
            *self.result.index_mut(from.to_int() as usize).m() = to;
            self.m().forwarded = true;
        } else {
            if FlagValues::TRACE_TURBO_JT.to_value() {
                printf(c"  fw %d -> %d (forward)\n".p(), rt::va!(from.to_int(), to.to_int()));
            }
            *self.result.index_mut(from.to_int() as usize).m() = to_to;
            self.m().forwarded = true;
        }
        if pop {
            self.stack.pop::<128>();
        }
    }

    #[inline]
    pub unsafe fn unvisited(&self) -> RpoNumber { RpoNumber::from_int(-1) }

    #[inline]
    pub unsafe fn onstack(&self) -> RpoNumber { RpoNumber::from_int(-2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecord {
    pub zone: Ptr<Zone>,
    pub gap_jump_records: ZoneUnorderedMapGapJumpRecordRecord,
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn destroy(&self) { self.gap_jump_records.destroy_2(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecordRecord {
    pub block: RpoNumber,
    pub instr: Ptr<Instruction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RpoNumberHash {
    pub _empty: u8,
}

impl RpoNumberHash {
    #[inline]
    pub unsafe fn call(self, key: RpoNumber) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: PhantomData }.call(key.to_int())
    }
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.gap_jump_records.construct(zone, 0);
    }

    #[inline]
    pub unsafe fn can_forward_gap_jump(
        &self,
        instr: Ptr<Instruction>,
        instr_block: RpoNumber,
        target_block: RpoNumber,
        forward_to: Ptr<RpoNumber>,
    ) -> bool {
        rt::dcheck!(matches!(instr.arch_opcode(), ArchOpcode::ArchJmp));
        let mut can_forward = false;
        let search = UnorderedMapGapJumpRecordRecord::find_mut(&self.gap_jump_records, target_block.p());
        if !eq(search, UnorderedMapGapJumpRecordRecord::end_mut(&self.gap_jump_records)) {
            let range = search.second.p();
            for record in rt::each(range.begin_mut(), range.end_mut()) {
                let record_instr = record.instr;
                rt::dcheck!(matches!(record_instr.arch_opcode(), ArchOpcode::ArchJmp));
                let mut is_same_instr = true;
                let mut i = GapPosition::FIRST_GAP_POSITION as i32;
                'outer: while i <= GapPosition::LAST_GAP_POSITION as i32 {
                    'next: {
                        let pos = GapPosition::from_raw(i as u32);
                        let record_move = record_instr.get_parallel_move_mut(pos);
                        let instr_move = instr.get_parallel_move_mut(pos);
                        if record_move.is_null() && instr_move.is_null() {
                            break 'next;
                        }
                        if record_move.is_null() != instr_move.is_null() || !record_move.equals(instr_move) {
                            is_same_instr = false;
                            break 'outer;
                        }
                    }
                    i += 1;
                }
                if is_same_instr {
                    // Found an instruction same as the recorded one.
                    *forward_to.m() = record.block;
                    can_forward = true;
                    break;
                }
            }
            if !can_forward {
                // No recorded instruction has been found for this target block,
                // so create a new record with the given instruction.
                search.second.push_back(Ptr::to(&mut GapJumpRecordRecord { block: instr_block, instr }));
            }
        } else {
            // This is the first explored gap jump to target block.
            let ins: pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeGapJumpRecordRecord>>>, bool> = {
                rt::local!(t, pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>);
                let mut t_2 = rt::room!(ZoneVector<GapJumpRecordRecord>);
                UnorderedMapGapJumpRecordRecord::insert(&self.gap_jump_records, {
                    t.construct_with_u1(target_block, {
                        t_2 = ZoneVector::<GapJumpRecordRecord>::new(self.zone);
                        t_2.p()
                    });
                    t
                })
            };
            if ins.second {
                ins.first.second.reserve(4);
                ins.first.second.push_back(Ptr::to(&mut GapJumpRecordRecord { block: instr_block, instr }));
            }
        }
        can_forward
    }
}

impl rt::Destroy for GapJumpRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapJumpRecord) { GapJumpRecord::destroy(&*this) }
}

impl JumpThreading {
    /// Compute the forwarding map of basic blocks to their ultimate destination.
    /// Returns {true} if there is at least one block that is forwarded.
    pub unsafe fn compute_forwarding(
        local_zone: Ptr<Zone>,
        result: Ptr<ZoneVector<RpoNumber>>,
        code: Ptr<InstructionSequence>,
    ) -> bool {
        rt::scoped!(ZoneStack<RpoNumber>, stack = ZoneStack::<RpoNumber>::new(local_zone));
        let state = JumpThreadingState { forwarded: false, result, stack: stack.p() };
        state.clear(code.instruction_block_count() as usize);
        let mut empty_deconstruct_frame_return_block = RpoNumber::invalid();
        let mut empty_deconstruct_frame_return_size: i32 = 0;
        let mut empty_no_deconstruct_frame_return_block = RpoNumber::invalid();
        let mut empty_no_deconstruct_frame_return_size: i32 = 0;
        rt::object!(record = GapJumpRecord::construct(local_zone));
        // Iterate over the blocks forward, pushing the blocks onto the stack.
        let range = code.instruction_blocks();
        for instruction_block in rt::values(range.begin(), range.end()) {
            let current = instruction_block.rpo_number();
            state.push_if_unvisited(current);
            // Process the stack, which implements DFS through empty blocks.
            while !state.stack.empty() {
                let block = code.instruction_block_at_mut(*state.stack.top_mut_3());
                // Process the instructions in a block up to a non-empty instruction.
                if FlagValues::TRACE_TURBO_JT.to_value() {
                    printf(c"jt [%d] B%d\n".p(), rt::va!(stack.size() as i32, block.rpo_number().to_int()));
                }
                let mut fw = block.rpo_number();
                let mut i = block.code_start();
                'outer: while i < block.code_end() {
                    'next: {
                        let instr = code.instruction_at(i);
                        if !instr.are_moves_redundant() {
                            trace!(c"  parallel move".p());
                            // can't skip instructions with non redundant moves, except when we
                            // can forward to a block with identical gap-moves.
                            if matches!(instr.arch_opcode(), ArchOpcode::ArchJmp) {
                                trace!(c" jmp".p());
                                // Never record or forward a block that constructs or deconstructs a
                                // frame: skipping it drops the frame transition, and forwarding
                                // another block into it (e.g. a loop backedge into B0) re-executes
                                // frame construction.
                                let mut forward_to = RpoNumber::new();
                                if !(block.must_deconstruct_frame() || block.must_construct_frame())
                                    && record.can_forward_gap_jump(
                                        instr,
                                        block.rpo_number(),
                                        code.input_rpo(instr, 0),
                                        forward_to.p(),
                                    )
                                {
                                    rt::dcheck!(forward_to.is_valid());
                                    fw = forward_to;
                                    if FlagValues::TRACE_TURBO_JT.to_value() {
                                        printf(
                                            c"\n  merge B%d into B%d".p(),
                                            rt::va!(block.rpo_number().to_int(), forward_to.to_int()),
                                        );
                                    }
                                }
                            }
                            trace!(c"\n".p());
                        } else if !matches!(FlagsModeField::decode(instr.opcode()), FlagsMode::Flags_none) {
                            // can't skip instructions with flags continuations.
                            trace!(c"  flags\n".p());
                        } else if instr.is_nop() {
                            // skip nops.
                            trace!(c"  nop\n".p());
                            break 'next;
                        } else if matches!(instr.arch_opcode(), ArchOpcode::ArchJmp) {
                            // try to forward the jump instruction.
                            trace!(c"  jmp\n".p());
                            // If this block constructs or deconstructs the frame, we can't
                            // forward it.
                            if !(block.must_deconstruct_frame() || block.must_construct_frame()) {
                                fw = code.input_rpo(instr, 0);
                            }
                        } else if instr.is_ret() {
                            trace!(c"  ret\n".p());
                            check_implies!(
                                block.must_construct_frame(),
                                block.must_deconstruct_frame(),
                                c"block->must_construct_frame() implies block->must_deconstruct_frame()"
                            );
                            // Only handle returns with immediate/constant operands, since
                            // they must always be the same for all returns in a function.
                            // Dynamic return values might use different registers at
                            // different return sites and therefore cannot be shared.
                            if instr.input_at_mut(0).is_immediate() {
                                let return_size =
                                    ImmediateOperand::cast_mut(instr.input_at_mut(0)).inline_int32_value();
                                // Instructions can be shared only for blocks that share
                                // the same |must_deconstruct_frame| attribute.
                                if block.must_deconstruct_frame() {
                                    if empty_deconstruct_frame_return_block.eq(RpoNumber::invalid()) {
                                        empty_deconstruct_frame_return_block = block.rpo_number();
                                        empty_deconstruct_frame_return_size = return_size;
                                    } else if empty_deconstruct_frame_return_size == return_size {
                                        fw = empty_deconstruct_frame_return_block;
                                        block.clear_must_deconstruct_frame();
                                    }
                                } else if empty_no_deconstruct_frame_return_block.eq(RpoNumber::invalid()) {
                                    empty_no_deconstruct_frame_return_block = block.rpo_number();
                                    empty_no_deconstruct_frame_return_size = return_size;
                                } else if empty_no_deconstruct_frame_return_size == return_size {
                                    fw = empty_no_deconstruct_frame_return_block;
                                }
                            }
                        } else {
                            // can't skip other instructions.
                            trace!(c"  other\n".p());
                        }
                        break 'outer;
                    }
                    i += 1;
                }
                state.forward(fw);
            }
        }
        if FlagValues::TRACE_TURBO_JT.to_value() {
            let mut i: i32 = 0;
            while i < result.size() as i32 {
                if FlagValues::TRACE_TURBO_JT.to_value() {
                    printf(c"B%d ".p(), rt::va!(i));
                }
                let to = result.index_mut(i as usize).to_int();
                if i != to {
                    if FlagValues::TRACE_TURBO_JT.to_value() {
                        printf(c"-> B%d\n".p(), rt::va!(to));
                    }
                } else if FlagValues::TRACE_TURBO_JT.to_value() {
                    printf(c"\n".p(), rt::va!());
                }
                i += 1;
            }
        }
        state.forwarded
    }

    /// Rewrite the instructions to forward jumps and branches.
    /// May also negate some branches.
    pub unsafe fn apply_forwarding(
        local_zone: Ptr<Zone>,
        result: Ptr<ZoneVector<RpoNumber>>,
        code: Ptr<InstructionSequence>,
    ) {
        if !V8_FLAGS.turbo_jt.to_value() {
            return;
        }
        // Skip empty blocks except for the first block.
        let mut ao: i32 = 0;
        let range = code.ao_blocks();
        for block in rt::values(range.begin(), range.end()) {
            let block_rpo = block.rpo_number();
            let block_num = block_rpo.to_int();
            let result_rpo = *result.index(block_num as usize);
            let skip = block_rpo.ne(RpoNumber::from_int(0)) && result_rpo.ne(block_rpo);
            if result_rpo.ne(block_rpo) {
                // We need the handler and switch target information to be propagated, so
                // that branch targets are annotated as necessary for control flow
                // integrity checks (when enabled).
                if code.instruction_block_at_mut(block_rpo).is_handler() {
                    code.instruction_block_at_mut(result_rpo).mark_handler();
                }
                if code.instruction_block_at_mut(block_rpo).is_table_switch_target() {
                    code.instruction_block_at_mut(result_rpo).set_table_switch_target(true);
                }
            }
            if skip {
                let mut instr_idx = block.code_start();
                while instr_idx < block.code_end() {
                    let instr = code.instruction_at(instr_idx);
                    rt::dcheck!(!matches!(FlagsModeField::decode(instr.opcode()), FlagsMode::Flags_branch));
                    if matches!(instr.arch_opcode(), ArchOpcode::ArchJmp)
                        || matches!(instr.arch_opcode(), ArchOpcode::ArchRet)
                    {
                        // Overwrite a redundant jump with a nop.
                        if FlagValues::TRACE_TURBO_JT.to_value() {
                            printf(c"jt-fw nop @%d\n".p(), rt::va!(instr_idx));
                        }
                        instr.overwrite_with_nop();
                        // Eliminate all the ParallelMoves.
                        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
                        while i <= GapPosition::LAST_GAP_POSITION as i32 {
                            let pos = GapPosition::from_raw(i as u32);
                            let instr_move = instr.get_parallel_move_mut(pos);
                            if !instr_move.is_null() {
                                instr_move.eliminate();
                            }
                            i += 1;
                        }
                        // If this block was marked as a handler or a switch target, it can be
                        // unmarked now.
                        code.instruction_block_at_mut(block_rpo).unmark_handler();
                        code.instruction_block_at_mut(block_rpo).set_table_switch_target(false);
                        code.instruction_block_at_mut(block_rpo).set_omitted_by_jump_threading();
                    }
                    instr_idx += 1;
                }
            }
            // Renumber the blocks so that is_next_in_assembly_order() will return true,
            // even if there are skipped blocks in-between.
            block.set_ao_number(RpoNumber::from_int(ao));
            if !skip {
                ao = ao.wrapping_add(1);
            }
        }
        // Patch RPO immediates.
        let rpo_immediates = code.rpo_immediates();
        let mut i: usize = 0;
        while i < rpo_immediates.size() {
            let rpo = *rpo_immediates.index_mut(i);
            if rpo.is_valid() {
                let fw = *result.index(rpo.to_int() as usize);
                if fw.ne(rpo) {
                    *rpo_immediates.index_mut(i).m() = fw;
                }
            }
            i += 1;
        }
    }
}
