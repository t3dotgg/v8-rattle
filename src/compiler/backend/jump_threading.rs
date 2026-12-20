// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/jump-threading.cc, src/compiler/backend/jump-threading.h

use crate::lib::__functional::hash::__Cr___hash_impl_caa6d;
use crate::lib::__utility::pair::{pair_159c, pair_const_RpoNumber_2ac4};
use crate::lib::stack::stack_RpoNumber_ZoneDeque_RpoNumber;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_RpoNumber_8105};
use crate::src::base::bit_field::{FlagsModeField, base_kShift_c9e3a};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::backend::instruction::{
    ImmediateOperand, Instruction, InstructionBlock, InstructionSequence, Instruction_GapPosition, ParallelMove,
    RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{kArchJmp, kArchRet, kFlags_none};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneUnorderedMap_RpoNumber_6b85, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingState {
    pub forwarded: bool,
    pub result: *mut ZoneVector<RpoNumber>,
    pub stack: *mut ZoneStack<RpoNumber>,
}

impl JumpThreadingState {
    #[inline]
    pub unsafe fn Clear(this: *mut Self, count: usize) {
        ZoneVector::<RpoNumber>::assign((*this).result, count, &Self::unvisited(this));
    }

    #[inline]
    pub unsafe fn PushIfUnvisited(this: *mut Self, num: RpoNumber) {
        if (*ZoneVector::<RpoNumber>::op_index((*this).result, num.ToInt() as usize)).op_eq(Self::unvisited(this)) {
            stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_push_T_a5aa7::<128>(
                (*this).stack as *mut stack_RpoNumber_ZoneDeque_RpoNumber,
                &raw const num,
            );
            *ZoneVector::<RpoNumber>::op_index((*this).result, num.ToInt() as usize) = Self::onstack(this);
        }
    }

    #[inline]
    pub unsafe fn Forward(this: *mut Self, to: RpoNumber) {
        let from = *stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_top_ce181::<128>(
            (*this).stack as *mut stack_RpoNumber_ZoneDeque_RpoNumber,
        );
        let to_to = *ZoneVector::<RpoNumber>::op_index((*this).result, to.ToInt() as usize);
        let mut pop = true;
        if to.op_eq(from) {
            if FlagValues::trace_turbo_jt.to_bool() {
                PrintF(c"  xx %d\n".as_ptr(), rt::va!(from.ToInt()));
            }
            *ZoneVector::<RpoNumber>::op_index((*this).result, from.ToInt() as usize) = from;
        } else if to_to.op_eq(Self::unvisited(this)) {
            if FlagValues::trace_turbo_jt.to_bool() {
                PrintF(c"  fw %d -> %d (recurse)\n".as_ptr(), rt::va!(from.ToInt(), to.ToInt()));
            }
            stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_push_T_a5aa7::<128>(
                (*this).stack as *mut stack_RpoNumber_ZoneDeque_RpoNumber,
                &raw const to,
            );
            *ZoneVector::<RpoNumber>::op_index((*this).result, to.ToInt() as usize) = Self::onstack(this);
            pop = false; // recurse.
        } else if to_to.op_eq(Self::onstack(this)) {
            if FlagValues::trace_turbo_jt.to_bool() {
                PrintF(c"  fw %d -> %d (cycle)\n".as_ptr(), rt::va!(from.ToInt(), to.ToInt()));
            }
            *ZoneVector::<RpoNumber>::op_index((*this).result, from.ToInt() as usize) = to;
            (*this).forwarded = true;
        } else {
            if FlagValues::trace_turbo_jt.to_bool() {
                PrintF(c"  fw %d -> %d (forward)\n".as_ptr(), rt::va!(from.ToInt(), to.ToInt()));
            }
            *ZoneVector::<RpoNumber>::op_index((*this).result, from.ToInt() as usize) = to_to;
            (*this).forwarded = true;
        }
        if pop {
            stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_pop_ab3a7::<128>(
                (*this).stack as *mut stack_RpoNumber_ZoneDeque_RpoNumber,
            );
        }
    }

    #[inline]
    pub unsafe fn unvisited(this: *mut Self) -> RpoNumber { RpoNumber::FromInt(-1) }

    #[inline]
    pub unsafe fn onstack(this: *mut Self) -> RpoNumber { RpoNumber::FromInt(-2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecord {
    pub zone_: *mut Zone,
    pub gap_jump_records_: ZoneUnorderedMap_RpoNumber_6b85,
}

impl rt::Destroy for GapJumpRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapJumpRecord) { GapJumpRecord::dtor(this) }
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_RpoNumber_6b85::internal_dtor_9126b(&raw mut (*this).gap_jump_records_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        ZoneUnorderedMap_RpoNumber_6b85::ctor_Zone_ptr(&raw mut (*this).gap_jump_records_, zone, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecord_Record {
    pub block: RpoNumber,
    pub instr: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapJumpRecord_RpoNumberHash {
    pub _empty: u8,
}

impl GapJumpRecord_RpoNumberHash {
    #[inline]
    pub unsafe fn call(self, key: RpoNumber) -> usize {
        __Cr___hash_impl_caa6d::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(key.ToInt())
    }
}

impl GapJumpRecord {
    #[inline]
    pub unsafe fn CanForwardGapJump(
        this: *mut Self,
        instr: *mut Instruction,
        instr_block: RpoNumber,
        target_block: RpoNumber,
        forward_to: *mut RpoNumber,
    ) -> bool {
        let mut can_forward = false;
        let search = unordered_map_RpoNumber_8105::find_RpoNumber_ref(
            &raw mut (*this).gap_jump_records_.base,
            &raw const target_block,
        );
        if !__Cr_op_eq_T_T_95895::<RpoNumber, ZoneVector<GapJumpRecord_Record>>(
            search,
            unordered_map_RpoNumber_8105::end(&raw mut (*this).gap_jump_records_.base),
        ) {
            let range_1 = &raw mut (*search.op_arrow()).second;
            for record in rt::each(
                ZoneVector::<GapJumpRecord_Record>::begin(range_1),
                ZoneVector::<GapJumpRecord_Record>::end(range_1),
            ) {
                let record_instr = (*record).instr;
                let mut is_same_instr = true;
                let mut i = Instruction::FIRST_GAP_POSITION as i32;
                'outer: while i <= Instruction::LAST_GAP_POSITION as i32 {
                    'next: {
                        let pos = i as Instruction_GapPosition;
                        let record_move = Instruction::GetParallelMove(record_instr, pos);
                        let instr_move = Instruction::GetParallelMove(instr, pos);
                        if record_move.is_null() && instr_move.is_null() {
                            break 'next;
                        }
                        if record_move.is_null() != instr_move.is_null()
                            || !ParallelMove::Equals(record_move, instr_move)
                        {
                            is_same_instr = false;
                            break 'outer;
                        }
                    }
                    i = i.wrapping_add(1);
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
                ZoneVector::<GapJumpRecord_Record>::internal_push_back_T_ed28d(
                    &raw mut (*search.op_arrow()).second,
                    &mut GapJumpRecord_Record { block: instr_block, instr },
                );
            }
        } else {
            // This is the first explored gap jump to target block.
            let ins: pair_159c = {
                rt::local!(t_1, pair_const_RpoNumber_2ac4);
                let mut t_2 = ZoneVector::<GapJumpRecord_Record>::new((*this).zone_);
                pair_const_RpoNumber_2ac4::__Cr_ctor_T_T_155_39f13(t_1, target_block, &raw mut t_2);
                unordered_map_RpoNumber_8105::insert_pair_const_RpoNumber_2ac4_ref(
                    &raw mut (*this).gap_jump_records_.base,
                    t_1,
                )
            };
            if ins.second {
                ZoneVector::<GapJumpRecord_Record>::internal_reserve_usize_5e1d3(
                    &raw mut (*ins.first.op_arrow()).second,
                    4,
                );
                ZoneVector::<GapJumpRecord_Record>::internal_push_back_T_ed28d(
                    &raw mut (*ins.first.op_arrow()).second,
                    &mut GapJumpRecord_Record { block: instr_block, instr },
                );
            }
        }
        can_forward
    }
}

impl JumpThreading {
    /// Compute the forwarding map of basic blocks to their ultimate destination.
    /// Returns {true} if there is at least one block that is forwarded.
    pub unsafe fn ComputeForwarding(
        local_zone: *mut Zone,
        result: *mut ZoneVector<RpoNumber>,
        code: *mut InstructionSequence,
    ) -> bool {
        let mut stack = ZoneStack::<RpoNumber>::new(local_zone);
        let _stack = rt::guard(&raw mut stack);
        let mut state = JumpThreadingState { forwarded: false, result, stack: &raw mut stack };
        JumpThreadingState::Clear(&raw mut state, InstructionSequence::InstructionBlockCount(code) as usize);
        let mut empty_deconstruct_frame_return_block = RpoNumber::Invalid();
        let mut empty_deconstruct_frame_return_size: i32 = 0;
        let mut empty_no_deconstruct_frame_return_block = RpoNumber::Invalid();
        let mut empty_no_deconstruct_frame_return_size: i32 = 0;
        rt::local!(record, GapJumpRecord);
        GapJumpRecord::ctor(record, local_zone);
        let _record = rt::guard(record);
        // Iterate over the blocks forward, pushing the blocks onto the stack.
        let range_1 = InstructionSequence::instruction_blocks(code);
        for instruction_block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let current = InstructionBlock::rpo_number(instruction_block);
            JumpThreadingState::PushIfUnvisited(&raw mut state, current);
            // Process the stack, which implements DFS through empty blocks.
            while !stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_empty_const_c3bf3(
                state.stack as *const stack_RpoNumber_ZoneDeque_RpoNumber,
            ) {
                let block = InstructionSequence::InstructionBlockAt(
                    code,
                    *stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_top_ce181::<128>(
                        state.stack as *mut stack_RpoNumber_ZoneDeque_RpoNumber,
                    ),
                );
                // Process the instructions in a block up to a non-empty instruction.
                if FlagValues::trace_turbo_jt.to_bool() {
                    PrintF(
                        c"jt [%d] B%d\n".as_ptr(),
                        rt::va!(
                            stack_RpoNumber_ZoneDeque_RpoNumber::__Cr_size_const_0de81(&raw const stack.base) as i32,
                            InstructionBlock::rpo_number(block).ToInt()
                        ),
                    );
                }
                let mut fw = InstructionBlock::rpo_number(block);
                let mut i = InstructionBlock::code_start(block);
                'outer: while i < InstructionBlock::code_end(block) {
                    'next: {
                        let instr = InstructionSequence::InstructionAt(code, i);
                        if !Instruction::AreMovesRedundant(instr) {
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  parallel move".as_ptr(), rt::va!());
                            }
                            // can't skip instructions with non redundant moves, except when we
                            // can forward to a block with identical gap-moves.
                            if Instruction::arch_opcode(instr) == kArchJmp {
                                if FlagValues::trace_turbo_jt.to_bool() {
                                    PrintF(c" jmp".as_ptr(), rt::va!());
                                }
                                // Never record or forward a block that constructs or deconstructs a
                                // frame: skipping it drops the frame transition, and forwarding
                                // another block into it (e.g. a loop backedge into B0) re-executes
                                // frame construction.
                                let mut forward_to = RpoNumber::new();
                                if !(InstructionBlock::must_deconstruct_frame(block)
                                    || InstructionBlock::must_construct_frame(block))
                                    && GapJumpRecord::CanForwardGapJump(
                                        record,
                                        instr,
                                        InstructionBlock::rpo_number(block),
                                        InstructionSequence::InputRpo(code, instr, 0),
                                        &raw mut forward_to,
                                    )
                                {
                                    fw = forward_to;
                                    if FlagValues::trace_turbo_jt.to_bool() {
                                        PrintF(
                                            c"\n  merge B%d into B%d".as_ptr(),
                                            rt::va!(InstructionBlock::rpo_number(block).ToInt(), forward_to.ToInt()),
                                        );
                                    }
                                }
                            }
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"\n".as_ptr(), rt::va!());
                            }
                        } else if FlagsModeField::base_decode_u32_f0a0f::<
                            { FlagsModeField::base_kMask_4535f },
                            { base_kShift_c9e3a },
                        >(Instruction::opcode(instr))
                            != kFlags_none
                        {
                            // can't skip instructions with flags continuations.
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  flags\n".as_ptr(), rt::va!());
                            }
                        } else if Instruction::IsNop(instr) {
                            // skip nops.
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  nop\n".as_ptr(), rt::va!());
                            }
                            break 'next;
                        } else if Instruction::arch_opcode(instr) == kArchJmp {
                            // try to forward the jump instruction.
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  jmp\n".as_ptr(), rt::va!());
                            }
                            // If this block constructs or deconstructs the frame, we can't
                            // forward it.
                            if !(InstructionBlock::must_deconstruct_frame(block)
                                || InstructionBlock::must_construct_frame(block))
                            {
                                fw = InstructionSequence::InputRpo(code, instr, 0);
                            }
                        } else if Instruction::IsRet(instr) {
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  ret\n".as_ptr(), rt::va!());
                            }
                            rt::check!(
                                !InstructionBlock::must_construct_frame(block)
                                    || InstructionBlock::must_deconstruct_frame(block),
                                V8_Fatal,
                                c"block->must_construct_frame() implies block->must_deconstruct_frame()"
                            );
                            // Only handle returns with immediate/constant operands, since
                            // they must always be the same for all returns in a function.
                            // Dynamic return values might use different registers at
                            // different return sites and therefore cannot be shared.
                            if (*Instruction::InputAt(instr, 0)).IsImmediate() {
                                let return_size = (*ImmediateOperand::compiler_cast_InstructionOperand_ptr_f8844(
                                    Instruction::InputAt(instr, 0),
                                ))
                                .inline_int32_value();
                                // Instructions can be shared only for blocks that share
                                // the same |must_deconstruct_frame| attribute.
                                if InstructionBlock::must_deconstruct_frame(block) {
                                    if empty_deconstruct_frame_return_block.op_eq(RpoNumber::Invalid()) {
                                        empty_deconstruct_frame_return_block = InstructionBlock::rpo_number(block);
                                        empty_deconstruct_frame_return_size = return_size;
                                    } else if empty_deconstruct_frame_return_size == return_size {
                                        fw = empty_deconstruct_frame_return_block;
                                        InstructionBlock::clear_must_deconstruct_frame(block);
                                    }
                                } else if empty_no_deconstruct_frame_return_block.op_eq(RpoNumber::Invalid()) {
                                    empty_no_deconstruct_frame_return_block = InstructionBlock::rpo_number(block);
                                    empty_no_deconstruct_frame_return_size = return_size;
                                } else if empty_no_deconstruct_frame_return_size == return_size {
                                    fw = empty_no_deconstruct_frame_return_block;
                                }
                            }
                        } else {
                            // can't skip other instructions.
                            if FlagValues::trace_turbo_jt.to_bool() {
                                PrintF(c"  other\n".as_ptr(), rt::va!());
                            }
                        }
                        break 'outer;
                    }
                    i = i.wrapping_add(1);
                }
                JumpThreadingState::Forward(&raw mut state, fw);
            }
        }
        if FlagValues::trace_turbo_jt.to_bool() {
            let mut i: i32 = 0;
            while i < ZoneVector::<RpoNumber>::size(result) as i32 {
                if FlagValues::trace_turbo_jt.to_bool() {
                    PrintF(c"B%d ".as_ptr(), rt::va!(i));
                }
                let to = (*ZoneVector::<RpoNumber>::op_index(result, i as usize)).ToInt();
                if i != to {
                    if FlagValues::trace_turbo_jt.to_bool() {
                        PrintF(c"-> B%d\n".as_ptr(), rt::va!(to));
                    }
                } else if FlagValues::trace_turbo_jt.to_bool() {
                    PrintF(c"\n".as_ptr(), rt::va!());
                }
                i = i.wrapping_add(1);
            }
        }
        state.forwarded
    }

    /// Rewrite the instructions to forward jumps and branches.
    /// May also negate some branches.
    pub unsafe fn ApplyForwarding(
        local_zone: *mut Zone,
        result: *const ZoneVector<RpoNumber>,
        code: *mut InstructionSequence,
    ) {
        if !(*v8_flags.p()).turbo_jt.to_bool() {
            return;
        }
        // Skip empty blocks except for the first block.
        let mut ao: i32 = 0;
        let range_1 = InstructionSequence::ao_blocks(code);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let block_rpo = InstructionBlock::rpo_number(block);
            let block_num = block_rpo.ToInt();
            let result_rpo = *ZoneVector::<RpoNumber>::op_index_const(result, block_num as usize);
            let skip = block_rpo.op_ne(RpoNumber::FromInt(0)) && result_rpo.op_ne(block_rpo);
            if result_rpo.op_ne(block_rpo) {
                // We need the handler and switch target information to be propagated, so
                // that branch targets are annotated as necessary for control flow
                // integrity checks (when enabled).
                if InstructionBlock::IsHandler(InstructionSequence::InstructionBlockAt(code, block_rpo)) {
                    InstructionBlock::MarkHandler(InstructionSequence::InstructionBlockAt(code, result_rpo));
                }
                if InstructionBlock::IsTableSwitchTarget(InstructionSequence::InstructionBlockAt(code, block_rpo)) {
                    InstructionBlock::set_table_switch_target(
                        InstructionSequence::InstructionBlockAt(code, result_rpo),
                        true,
                    );
                }
            }
            if skip {
                let mut instr_idx = InstructionBlock::code_start(block);
                while instr_idx < InstructionBlock::code_end(block) {
                    let instr = InstructionSequence::InstructionAt(code, instr_idx);
                    if Instruction::arch_opcode(instr) == kArchJmp || Instruction::arch_opcode(instr) == kArchRet {
                        // Overwrite a redundant jump with a nop.
                        if FlagValues::trace_turbo_jt.to_bool() {
                            PrintF(c"jt-fw nop @%d\n".as_ptr(), rt::va!(instr_idx));
                        }
                        Instruction::OverwriteWithNop(instr);
                        // Eliminate all the ParallelMoves.
                        let mut i = Instruction::FIRST_GAP_POSITION as i32;
                        while i <= Instruction::LAST_GAP_POSITION as i32 {
                            let pos = i as Instruction_GapPosition;
                            let instr_move = Instruction::GetParallelMove(instr, pos);
                            if !instr_move.is_null() {
                                ParallelMove::Eliminate(instr_move);
                            }
                            i = i.wrapping_add(1);
                        }
                        // If this block was marked as a handler or a switch target, it can be
                        // unmarked now.
                        InstructionBlock::UnmarkHandler(InstructionSequence::InstructionBlockAt(code, block_rpo));
                        InstructionBlock::set_table_switch_target(
                            InstructionSequence::InstructionBlockAt(code, block_rpo),
                            false,
                        );
                        InstructionBlock::set_omitted_by_jump_threading(InstructionSequence::InstructionBlockAt(
                            code, block_rpo,
                        ));
                    }
                    instr_idx = instr_idx.wrapping_add(1);
                }
            }
            // Renumber the blocks so that IsNextInAssemblyOrder() will return true,
            // even if there are skipped blocks in-between.
            InstructionBlock::set_ao_number(block, RpoNumber::FromInt(ao));
            if !skip {
                ao = ao.wrapping_add(1);
            }
        }
        // Patch RPO immediates.
        let rpo_immediates = InstructionSequence::rpo_immediates(code);
        let mut i: usize = 0;
        while i < ZoneVector::<RpoNumber>::size(rpo_immediates) {
            let rpo = *ZoneVector::<RpoNumber>::op_index(rpo_immediates, i);
            if rpo.IsValid() {
                let fw = *ZoneVector::<RpoNumber>::op_index_const(result, rpo.ToInt() as usize);
                if fw.op_ne(rpo) {
                    *ZoneVector::<RpoNumber>::op_index(rpo_immediates, i) = fw;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

/// Forwards jumps to empty basic blocks that end with a second jump to the
/// destination of the second jump, transitively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreading {
    pub _empty: u8,
}
