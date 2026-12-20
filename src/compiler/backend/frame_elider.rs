// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/frame-elider.cc, src/compiler/backend/frame-elider.h

use crate::lib::iterator::{ne, reverse_iterator};
use crate::src::base::iterator::reversed;
use crate::src::compiler::backend::instruction::{
    ImmediateOperand, Instruction, InstructionBlock, InstructionSequence, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::zone::zone_containers::ZoneVector;

/// Determine which instruction blocks need a frame and where frames must be
/// constructed/deconstructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameElider {
    pub code: *mut InstructionSequence,
    pub has_dummy_end_block: bool,
    pub is_wasm_to_js: bool,
}

impl FrameElider {
    pub unsafe fn construct(
        this: *mut Self,
        code: *mut InstructionSequence,
        has_dummy_end_block: bool,
        is_wasm_to_js: bool,
    ) {
        (*this).code = code;
        (*this).has_dummy_end_block = has_dummy_end_block;
        (*this).is_wasm_to_js = is_wasm_to_js;
    }

    pub unsafe fn run(this: *mut Self) {
        if (*V8_FLAGS.p()).turbo_elide_frames.to_bool() {
            Self::mark_blocks(this);
            Self::propagate_marks(this);
        }
        Self::mark_de_construction(this);
    }

    pub unsafe fn mark_blocks(this: *mut Self) {
        let range = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            if InstructionBlock::needs_frame(block) {
                continue;
            }
            let mut i = InstructionBlock::code_start(block);
            while i < InstructionBlock::code_end(block) {
                let instr = Self::instruction_at(this, i) as *const Instruction;
                if Instruction::is_call(instr)
                    || Instruction::is_deoptimize_call(instr)
                    || matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchStackPointerGreaterThan)
                    || matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchFramePointer)
                {
                    InstructionBlock::mark_needs_frame(block);
                    break;
                }
                if matches!(Instruction::arch_opcode(instr), ArchOpcode::ArchStackSlot)
                    && (((*Instruction::input_at(instr, 0)).is_immediate()
                        && InstructionSequence::get_immediate(
                            (*this).code,
                            ImmediateOperand::cast_2(Instruction::input_at(instr, 0)),
                        )
                        .to_int32()
                            > 0)
                        || (*this).is_wasm_to_js)
                {
                    // We shouldn't allow accesses to the stack below the current stack
                    // pointer (indicated by positive slot indices).
                    // This is in particular because signal handlers (which could, of
                    // course, be triggered at any point in time) will overwrite this
                    // memory.
                    // Additionally wasm-to-JS code always requires a frame to address
                    // stack slots, because the stack pointer may switch to the central
                    // stack at the beginning of the code.
                    InstructionBlock::mark_needs_frame(block);
                    break;
                }
                i += 1;
            }
        }
    }

    pub unsafe fn propagate_marks(this: *mut Self) {
        while Self::propagate_in_order(this) || Self::propagate_reversed(this) {}
    }

    pub unsafe fn mark_de_construction(this: *mut Self) {
        let range = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            if InstructionBlock::needs_frame(block) {
                // Special case: The start block needs a frame.
                if ZoneVector::<RpoNumber>::empty(InstructionBlock::predecessors(block)) {
                    InstructionBlock::mark_must_construct_frame(block);
                    if InstructionBlock::successor_count(block) == 0 {
                        // We only have a single block, so the block also needs to be marked
                        // to deconstruct the frame.
                        let last = Self::instruction_at(this, InstructionBlock::last_instruction_index(block))
                            as *const Instruction;
                        // The only cases when we need to deconstruct are ret and jump.
                        if Instruction::is_ret(last) || Instruction::is_jump(last) {
                            InstructionBlock::mark_must_deconstruct_frame(block);
                        }
                    }
                }
                // Find "frame -> no frame" transitions, inserting frame
                // deconstructions.
                let range_2 = InstructionBlock::successors(block);
                for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                    if !InstructionBlock::needs_frame(Self::instruction_block_at(this, *succ)) {
                        let last = Self::instruction_at(this, InstructionBlock::last_instruction_index(block))
                            as *const Instruction;
                        if Instruction::is_tail_call(last) || Instruction::is_deoptimize_call(last) {
                            // We need to keep the frame if we exit the block through any
                            // of these.
                            continue;
                        }
                        // The only cases when we need to deconstruct are ret and jump.
                        InstructionBlock::mark_must_deconstruct_frame(block);
                    }
                }
                if InstructionBlock::successor_count(block) == 0 {
                    let last = Self::instruction_at(this, InstructionBlock::last_instruction_index(block))
                        as *const Instruction;
                    // The only cases when we need to deconstruct are ret and jump.
                    if Instruction::is_ret(last) || Instruction::is_jump(last) {
                        InstructionBlock::mark_must_deconstruct_frame(block);
                    }
                }
            } else {
                // Find "no frame -> frame" transitions, inserting frame constructions.
                let range_2 = InstructionBlock::successors(block);
                for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                    if InstructionBlock::needs_frame(Self::instruction_block_at(this, *succ)) {
                        InstructionBlock::mark_must_construct_frame(Self::instruction_block_at(this, *succ));
                    }
                }
            }
        }
    }

    pub unsafe fn propagate_in_order(this: *mut Self) -> bool {
        let mut changed = false;
        let range = Self::instruction_blocks(this);
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            changed |= Self::propagate_into_block(this, block);
        }
        changed
    }

    pub unsafe fn propagate_reversed(this: *mut Self) -> bool {
        let mut changed = false;
        let range = reversed::<
            *const ZoneVector<*mut InstructionBlock>,
            reverse_iterator<*const *mut InstructionBlock>,
            ZoneVector<*mut InstructionBlock>,
        >(Self::instruction_blocks(this));
        let mut begin = range.begin();
        let end = range.end();
        while ne::<*mut InstructionBlock>(begin, end) {
            let block = *begin.deref_2();
            changed |= Self::propagate_into_block(this, block);
            reverse_iterator::<*const *mut InstructionBlock>::inc_2(&raw mut begin);
        }
        changed
    }

    pub unsafe fn propagate_into_block(this: *mut Self, block: *mut InstructionBlock) -> bool {
        // Already marked, nothing to do...
        if InstructionBlock::needs_frame(block) {
            return false;
        }
        // Turbofan does have an empty dummy end block, which we need to ignore here.
        // However, Turboshaft does not have such a block.
        if (*this).has_dummy_end_block {
            // Never mark the dummy end node, otherwise we might incorrectly decide to
            // put frame deconstruction code there later,
            if ZoneVector::<RpoNumber>::empty(InstructionBlock::successors(block)) {
                return false;
            }
        }
        // Propagate towards the end ("downwards") if there is a predecessor needing
        // a frame, but don't "bleed" from deferred code to non-deferred code.
        let range = InstructionBlock::predecessors(block);
        for pred in rt::each(ZoneVector::<RpoNumber>::begin(range), ZoneVector::<RpoNumber>::end(range)) {
            if InstructionBlock::needs_frame(Self::instruction_block_at(this, *pred))
                && (!InstructionBlock::is_deferred(Self::instruction_block_at(this, *pred))
                    || InstructionBlock::is_deferred(block))
            {
                InstructionBlock::mark_needs_frame(block);
                return true;
            }
        }
        // Propagate towards start ("upwards")
        let mut need_frame_successors = false;
        if InstructionBlock::successor_count(block) == 1 {
            // For single successors, propagate the needs_frame information.
            need_frame_successors = InstructionBlock::needs_frame(Self::instruction_block_at(
                this,
                *ZoneVector::<RpoNumber>::index(InstructionBlock::successors(block), 0),
            ));
        } else {
            // For multiple successors, each successor must only have a single
            // predecessor (because the graph is in edge-split form), so each successor
            // can independently create/dismantle a frame if needed. Given this
            // independent control, only propagate needs_frame if all non-deferred
            // blocks need a frame.
            let range_2 = InstructionBlock::successors(block);
            for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                let successor_block = Self::instruction_block_at(this, *succ);
                if !InstructionBlock::is_deferred(successor_block) {
                    if InstructionBlock::needs_frame(successor_block) {
                        need_frame_successors = true;
                    } else {
                        return false;
                    }
                }
            }
        }
        if need_frame_successors {
            InstructionBlock::mark_needs_frame(block);
            true
        } else {
            false
        }
    }

    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        InstructionSequence::instruction_blocks((*this).code)
    }

    pub unsafe fn instruction_block_at(this: *const Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        InstructionSequence::instruction_block_at((*this).code, rpo_number)
    }

    pub unsafe fn instruction_at(this: *const Self, index: i32) -> *mut Instruction {
        InstructionSequence::instruction_at((*this).code, index)
    }
}
