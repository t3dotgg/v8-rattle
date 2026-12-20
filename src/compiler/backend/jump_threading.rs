// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/jump-threading.cc, src/compiler/backend/jump-threading.h

use crate::lib::functional::__hash_impl;
use crate::lib::hash_table::{HashNodeGapJumpRecordRecord, __hash_iterator};
use crate::lib::stack::stack;
use crate::lib::unordered_map::{UnorderedMapGapJumpRecordRecord, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::src::base::bit_field::FlagsModeField;
use crate::src::base::logging::check_implies;
use crate::src::compiler::backend::instruction::{
    GapPosition, ImmediateOperand, Instruction, InstructionBlock, InstructionSequence, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsMode};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    InstructionBlocks, ZoneDeque, ZoneStack, ZoneUnorderedMapGapJumpRecordRecord, ZoneVector,
};

/// Forwards jumps to empty basic blocks that end with a second jump to the
/// destination of the second jump, transitively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreading {
    pub _empty: u8,
}

macro_rules! trace {
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_JT.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingState {
    pub forwarded: bool,
    pub result: *mut ZoneVector<RpoNumber>,
    pub stack: *mut ZoneStack<RpoNumber>,
}

impl JumpThreadingState {
    #[inline]
    pub unsafe fn clear(this: *mut Self, count: usize) {
        ZoneVector::<RpoNumber>::assign_usize((*this).result, count, &Self::unvisited(this));
    }

    #[inline]
    pub unsafe fn push_if_unvisited(this: *mut Self, num: RpoNumber) {
        if (*ZoneVector::<RpoNumber>::index_mut((*this).result, num.to_int() as usize)).eq(Self::unvisited(this)) {
            stack::<RpoNumber, ZoneDeque<RpoNumber>>::push_copy::<128>(
                (*this).stack as *mut stack<RpoNumber, ZoneDeque<RpoNumber>>,
                &raw const num,
            );
            *ZoneVector::<RpoNumber>::index_mut((*this).result, num.to_int() as usize) = Self::onstack(this);
        }
    }

    #[inline]
    pub unsafe fn forward(this: *mut Self, to: RpoNumber) {
        let from = *stack::<RpoNumber, ZoneDeque<RpoNumber>>::top_mut_2::<128>(
            (*this).stack as *mut stack<RpoNumber, ZoneDeque<RpoNumber>>,
        );
        let to_to = *ZoneVector::<RpoNumber>::index_mut((*this).result, to.to_int() as usize);
        let mut pop = true;
        if to.eq(from) {
            if FlagValues::TRACE_TURBO_JT.to_bool() {
                print_f(c"  xx %d\n".as_ptr(), rt::va!(from.to_int()));
            }
            *ZoneVector::<RpoNumber>::index_mut((*this).result, from.to_int() as usize) = from;
        } else if to_to.eq(Self::unvisited(this)) {
            if FlagValues::TRACE_TURBO_JT.to_bool() {
                print_f(c"  fw %d -> %d (recurse)\n".as_ptr(), rt::va!(from.to_int(), to.to_int()));
            }
            stack::<RpoNumber, ZoneDeque<RpoNumber>>::push_copy::<128>(
                (*this).stack as *mut stack<RpoNumber, ZoneDeque<RpoNumber>>,
                &raw const to,
            );
            *ZoneVector::<RpoNumber>::index_mut((*this).result, to.to_int() as usize) = Self::onstack(this);
            pop = false; // recurse.
        } else if to_to.eq(Self::onstack(this)) {
            if FlagValues::TRACE_TURBO_JT.to_bool() {
                print_f(c"  fw %d -> %d (cycle)\n".as_ptr(), rt::va!(from.to_int(), to.to_int()));
            }
            *ZoneVector::<RpoNumber>::index_mut((*this).result, from.to_int() as usize) = to;
            (*this).forwarded = true;
        } else {
            if FlagValues::TRACE_TURBO_JT.to_bool() {
                print_f(c"  fw %d -> %d (forward)\n".as_ptr(), rt::va!(from.to_int(), to.to_int()));
            }
            *ZoneVector::<RpoNumber>::index_mut((*this).result, from.to_int() as usize) = to_to;
            (*this).forwarded = true;
        }
        if pop {
            stack::<RpoNumber, ZoneDeque<RpoNumber>>::pop::<128>(
                (*this).stack as *mut stack<RpoNumber, ZoneDeque<RpoNumber>>,
            );
        }
    }

    #[inline]
    pub unsafe fn unvisited(this: *mut Self) -> RpoNumber { RpoNumber::from_int(-1) }

    #[inline]
    pub unsafe fn onstack(this: *mut Self) -> RpoNumber { RpoNumber::from_int(-2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecord {
    pub zone: *mut Zone,
    pub gap_jump_records: ZoneUnorderedMapGapJumpRecordRecord,
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapGapJumpRecordRecord::destroy_2(&raw mut (*this).gap_jump_records);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecordRecord {
    pub block: RpoNumber,
    pub instr: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RpoNumberHash {
    pub _empty: u8,
}

impl RpoNumberHash {
    #[inline]
    pub unsafe fn call(self, key: RpoNumber) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(key.to_int())
    }
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        ZoneUnorderedMapGapJumpRecordRecord::construct(&raw mut (*this).gap_jump_records, zone, 0);
    }

    #[inline]
    pub unsafe fn can_forward_gap_jump(
        this: *mut Self,
        instr: *mut Instruction,
        instr_block: RpoNumber,
        target_block: RpoNumber,
        forward_to: *mut RpoNumber,
    ) -> bool {
        let mut can_forward = false;
        let search =
            UnorderedMapGapJumpRecordRecord::find_mut(&raw mut (*this).gap_jump_records.base, &raw const target_block);
        if !eq::<RpoNumber, ZoneVector<GapJumpRecordRecord>>(
            search,
            UnorderedMapGapJumpRecordRecord::end_mut(&raw mut (*this).gap_jump_records.base),
        ) {
            let range = &raw mut (*search.arrow()).second;
            for record in rt::each(
                ZoneVector::<GapJumpRecordRecord>::begin_mut(range),
                ZoneVector::<GapJumpRecordRecord>::end_mut(range),
            ) {
                let record_instr = (*record).instr;
                let mut is_same_instr = true;
                let mut i = GapPosition::FIRST_GAP_POSITION as i32;
                'outer: while i <= GapPosition::LAST_GAP_POSITION as i32 {
                    'next: {
                        let pos = GapPosition::from_raw(i as u32);
                        let record_move = Instruction::get_parallel_move_mut(record_instr, pos);
                        let instr_move = Instruction::get_parallel_move_mut(instr, pos);
                        if record_move.is_null() && instr_move.is_null() {
                            break 'next;
                        }
                        if record_move.is_null() != instr_move.is_null()
                            || !ParallelMove::equals(record_move, instr_move)
                        {
                            is_same_instr = false;
                            break 'outer;
                        }
                    }
                    i += 1;
                }
                if is_same_instr {
                    // Found an instruction same as the recorded one.
                    *forward_to = (*record).block;
                    can_forward = true;
                    break;
                }
            }
            if !can_forward {
                // No recorded instruction has been found for this target block,
                // so create a new record with the given instruction.
                ZoneVector::<GapJumpRecordRecord>::push_back(
                    &raw mut (*search.arrow()).second,
                    &mut GapJumpRecordRecord { block: instr_block, instr },
                );
            }
        } else {
            // This is the first explored gap jump to target block.
            let ins: pair<__hash_map_iterator<__hash_iterator<*mut HashNodeGapJumpRecordRecord>>, bool> = {
                rt::local!(t, pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>);
                let mut t_2 = ZoneVector::<GapJumpRecordRecord>::new((*this).zone);
                pair::<RpoNumber, ZoneVector<GapJumpRecordRecord>>::construct_with_u1::<
                    *mut ZoneVector<GapJumpRecordRecord>,
                    0,
                >(t, target_block, &raw mut t_2);
                UnorderedMapGapJumpRecordRecord::insert(&raw mut (*this).gap_jump_records.base, t)
            };
            if ins.second {
                ZoneVector::<GapJumpRecordRecord>::reserve(&raw mut (*ins.first.arrow()).second, 4);
                ZoneVector::<GapJumpRecordRecord>::push_back(
                    &raw mut (*ins.first.arrow()).second,
                    &mut GapJumpRecordRecord { block: instr_block, instr },
                );
            }
        }
        can_forward
    }
}

impl rt::Destroy for GapJumpRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapJumpRecord) { GapJumpRecord::destroy(this) }
}

impl JumpThreading {
    /// Compute the forwarding map of basic blocks to their ultimate destination.
    /// Returns {true} if there is at least one block that is forwarded.
    pub unsafe fn compute_forwarding(
        local_zone: *mut Zone,
        result: *mut ZoneVector<RpoNumber>,
        code: *mut InstructionSequence,
    ) -> bool {
        rt::scoped!(ZoneStack<RpoNumber>, stack = ZoneStack::<RpoNumber>::new(local_zone));
        let mut state = JumpThreadingState { forwarded: false, result, stack: &raw mut stack };
        JumpThreadingState::clear(&raw mut state, InstructionSequence::instruction_block_count(code) as usize);
        let mut empty_deconstruct_frame_return_block = RpoNumber::invalid();
        let mut empty_deconstruct_frame_return_size: i32 = 0;
        let mut empty_no_deconstruct_frame_return_block = RpoNumber::invalid();
        let mut empty_no_deconstruct_frame_return_size: i32 = 0;
        rt::object!(record = GapJumpRecord::construct(local_zone));
        // Iterate over the blocks forward, pushing the blocks onto the stack.
        let range = InstructionSequence::instruction_blocks(code);
        for instruction_block in rt::values(InstructionBlocks::begin(range), InstructionBlocks::end(range)) {
            let current = InstructionBlock::rpo_number(instruction_block);
            JumpThreadingState::push_if_unvisited(&raw mut state, current);
            // Process the stack, which implements DFS through empty blocks.
            while !stack::<RpoNumber, ZoneDeque<RpoNumber>>::empty(
                state.stack as *const stack<RpoNumber, ZoneDeque<RpoNumber>>,
            ) {
                let block = InstructionSequence::instruction_block_at_mut(
                    code,
                    *stack::<RpoNumber, ZoneDeque<RpoNumber>>::top_mut_2::<128>(
                        state.stack as *mut stack<RpoNumber, ZoneDeque<RpoNumber>>,
                    ),
                );
                // Process the instructions in a block up to a non-empty instruction.
                if FlagValues::TRACE_TURBO_JT.to_bool() {
                    print_f(
                        c"jt [%d] B%d\n".as_ptr(),
                        rt::va!(
                            stack::<RpoNumber, ZoneDeque<RpoNumber>>::size(&raw const stack.base) as i32,
                            InstructionBlock::rpo_number(block).to_int()
                        ),
                    );
                }
                let mut fw = InstructionBlock::rpo_number(block);
                let mut i = InstructionBlock::code_start(block);
                'outer: while i < InstructionBlock::code_end(block) {
                    'next: {
                        let instr = InstructionSequence::instruction_at(code, i);
                        if !Instruction::are_moves_redundant(instr) {
                            trace!(c"  parallel move".as_ptr());
                            // can't skip instructions with non redundant moves, except when we
                            // can forward to a block with identical gap-moves.
                            if matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchJmp) {
                                trace!(c" jmp".as_ptr());
                                // Never record or forward a block that constructs or deconstructs a
                                // frame: skipping it drops the frame transition, and forwarding
                                // another block into it (e.g. a loop backedge into B0) re-executes
                                // frame construction.
                                let mut forward_to = RpoNumber::new();
                                if !(InstructionBlock::must_deconstruct_frame(block)
                                    || InstructionBlock::must_construct_frame(block))
                                    && GapJumpRecord::can_forward_gap_jump(
                                        record,
                                        instr,
                                        InstructionBlock::rpo_number(block),
                                        InstructionSequence::input_rpo(code, instr, 0),
                                        &raw mut forward_to,
                                    )
                                {
                                    fw = forward_to;
                                    if FlagValues::TRACE_TURBO_JT.to_bool() {
                                        print_f(
                                            c"\n  merge B%d into B%d".as_ptr(),
                                            rt::va!(InstructionBlock::rpo_number(block).to_int(), forward_to.to_int()),
                                        );
                                    }
                                }
                            }
                            trace!(c"\n".as_ptr());
                        } else if !matches!(FlagsModeField::decode(Instruction::opcode(instr)), FlagsMode::Flags_none) {
                            // can't skip instructions with flags continuations.
                            trace!(c"  flags\n".as_ptr());
                        } else if Instruction::is_nop(instr) {
                            // skip nops.
                            trace!(c"  nop\n".as_ptr());
                            break 'next;
                        } else if matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchJmp) {
                            // try to forward the jump instruction.
                            trace!(c"  jmp\n".as_ptr());
                            // If this block constructs or deconstructs the frame, we can't
                            // forward it.
                            if !(InstructionBlock::must_deconstruct_frame(block)
                                || InstructionBlock::must_construct_frame(block))
                            {
                                fw = InstructionSequence::input_rpo(code, instr, 0);
                            }
                        } else if Instruction::is_ret(instr) {
                            trace!(c"  ret\n".as_ptr());
                            check_implies!(
                                InstructionBlock::must_construct_frame(block),
                                InstructionBlock::must_deconstruct_frame(block),
                                c"block->must_construct_frame() implies block->must_deconstruct_frame()"
                            );
                            // Only handle returns with immediate/constant operands, since
                            // they must always be the same for all returns in a function.
                            // Dynamic return values might use different registers at
                            // different return sites and therefore cannot be shared.
                            if (*Instruction::input_at_mut(instr, 0)).is_immediate() {
                                let return_size = (*ImmediateOperand::cast_mut(Instruction::input_at_mut(instr, 0)))
                                    .inline_int32_value();
                                // Instructions can be shared only for blocks that share
                                // the same |must_deconstruct_frame| attribute.
                                if InstructionBlock::must_deconstruct_frame(block) {
                                    if empty_deconstruct_frame_return_block.eq(RpoNumber::invalid()) {
                                        empty_deconstruct_frame_return_block = InstructionBlock::rpo_number(block);
                                        empty_deconstruct_frame_return_size = return_size;
                                    } else if empty_deconstruct_frame_return_size == return_size {
                                        fw = empty_deconstruct_frame_return_block;
                                        InstructionBlock::clear_must_deconstruct_frame(block);
                                    }
                                } else if empty_no_deconstruct_frame_return_block.eq(RpoNumber::invalid()) {
                                    empty_no_deconstruct_frame_return_block = InstructionBlock::rpo_number(block);
                                    empty_no_deconstruct_frame_return_size = return_size;
                                } else if empty_no_deconstruct_frame_return_size == return_size {
                                    fw = empty_no_deconstruct_frame_return_block;
                                }
                            }
                        } else {
                            // can't skip other instructions.
                            trace!(c"  other\n".as_ptr());
                        }
                        break 'outer;
                    }
                    i += 1;
                }
                JumpThreadingState::forward(&raw mut state, fw);
            }
        }
        if FlagValues::TRACE_TURBO_JT.to_bool() {
            let mut i: i32 = 0;
            while i < ZoneVector::<RpoNumber>::size(result) as i32 {
                if FlagValues::TRACE_TURBO_JT.to_bool() {
                    print_f(c"B%d ".as_ptr(), rt::va!(i));
                }
                let to = (*ZoneVector::<RpoNumber>::index_mut(result, i as usize)).to_int();
                if i != to {
                    if FlagValues::TRACE_TURBO_JT.to_bool() {
                        print_f(c"-> B%d\n".as_ptr(), rt::va!(to));
                    }
                } else if FlagValues::TRACE_TURBO_JT.to_bool() {
                    print_f(c"\n".as_ptr(), rt::va!());
                }
                i += 1;
            }
        }
        state.forwarded
    }

    /// Rewrite the instructions to forward jumps and branches.
    /// May also negate some branches.
    pub unsafe fn apply_forwarding(
        local_zone: *mut Zone,
        result: *const ZoneVector<RpoNumber>,
        code: *mut InstructionSequence,
    ) {
        if !V8_FLAGS.turbo_jt.to_bool() {
            return;
        }
        // Skip empty blocks except for the first block.
        let mut ao: i32 = 0;
        let range = InstructionSequence::ao_blocks(code);
        for block in rt::values(InstructionBlocks::begin(range), InstructionBlocks::end(range)) {
            let block_rpo = InstructionBlock::rpo_number(block);
            let block_num = block_rpo.to_int();
            let result_rpo = *ZoneVector::<RpoNumber>::index(result, block_num as usize);
            let skip = block_rpo.ne(RpoNumber::from_int(0)) && result_rpo.ne(block_rpo);
            if result_rpo.ne(block_rpo) {
                // We need the handler and switch target information to be propagated, so
                // that branch targets are annotated as necessary for control flow
                // integrity checks (when enabled).
                if InstructionBlock::is_handler(InstructionSequence::instruction_block_at_mut(code, block_rpo)) {
                    InstructionBlock::mark_handler(InstructionSequence::instruction_block_at_mut(code, result_rpo));
                }
                if InstructionBlock::is_table_switch_target(InstructionSequence::instruction_block_at_mut(
                    code, block_rpo,
                )) {
                    InstructionBlock::set_table_switch_target(
                        InstructionSequence::instruction_block_at_mut(code, result_rpo),
                        true,
                    );
                }
            }
            if skip {
                let mut instr_idx = InstructionBlock::code_start(block);
                while instr_idx < InstructionBlock::code_end(block) {
                    let instr = InstructionSequence::instruction_at(code, instr_idx);
                    if matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchJmp)
                        || matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchRet)
                    {
                        // Overwrite a redundant jump with a nop.
                        if FlagValues::TRACE_TURBO_JT.to_bool() {
                            print_f(c"jt-fw nop @%d\n".as_ptr(), rt::va!(instr_idx));
                        }
                        Instruction::overwrite_with_nop(instr);
                        // Eliminate all the ParallelMoves.
                        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
                        while i <= GapPosition::LAST_GAP_POSITION as i32 {
                            let pos = GapPosition::from_raw(i as u32);
                            let instr_move = Instruction::get_parallel_move_mut(instr, pos);
                            if !instr_move.is_null() {
                                ParallelMove::eliminate(instr_move);
                            }
                            i += 1;
                        }
                        // If this block was marked as a handler or a switch target, it can be
                        // unmarked now.
                        InstructionBlock::unmark_handler(InstructionSequence::instruction_block_at_mut(
                            code, block_rpo,
                        ));
                        InstructionBlock::set_table_switch_target(
                            InstructionSequence::instruction_block_at_mut(code, block_rpo),
                            false,
                        );
                        InstructionBlock::set_omitted_by_jump_threading(InstructionSequence::instruction_block_at_mut(
                            code, block_rpo,
                        ));
                    }
                    instr_idx += 1;
                }
            }
            // Renumber the blocks so that is_next_in_assembly_order() will return true,
            // even if there are skipped blocks in-between.
            InstructionBlock::set_ao_number(block, RpoNumber::from_int(ao));
            if !skip {
                ao = ao.wrapping_add(1);
            }
        }
        // Patch RPO immediates.
        let rpo_immediates = InstructionSequence::rpo_immediates(code);
        let mut i: usize = 0;
        while i < ZoneVector::<RpoNumber>::size(rpo_immediates) {
            let rpo = *ZoneVector::<RpoNumber>::index_mut(rpo_immediates, i);
            if rpo.is_valid() {
                let fw = *ZoneVector::<RpoNumber>::index(result, rpo.to_int() as usize);
                if fw.ne(rpo) {
                    *ZoneVector::<RpoNumber>::index_mut(rpo_immediates, i) = fw;
                }
            }
            i += 1;
        }
    }
}
